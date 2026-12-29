//! La capa de seguridad HTTP: Host, CSRF, Origin, cabeceras y cuerpo.
//!
//! Dos capas con alcances distintos, a propósito:
//!
//! - [`global`] envuelve todo el router —API, panel, `404` y `405`— y
//!   juzga el `Host`, limita el cuerpo de la API a 1 MiB y pone las
//!   cabeceras de seguridad en **toda** respuesta, incluidos sus propios
//!   rechazos.
//! - [`mutacion_o_sse`] va con `route_layer` solo sobre las rutas
//!   declaradas de mutación y de SSE, como el *gate* de sesión: así no
//!   alcanza a los *fallbacks* y un método no declarado sigue siendo
//!   `405` con envoltura, no un `403` CSRF.
//!
//! La cookie de sesión es `SameSite=Strict`, pero eso no basta como
//! única defensa: la cabecera `x-podpot-request` es lo que una página
//! ajena no puede poner sin pasar por CORS, y no hay CORS. El `Host`
//! permitido corta el *DNS rebinding* contra el loopback y el proxy que
//! no preserva el host público.

use std::net::IpAddr;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::config::partir_host_puerto;
use crate::error::AppError;
use crate::state::AppState;

/// La cabecera que toda mutación de la API tiene que traer, con valor `1`.
///
/// Es una cabecera personalizada a propósito: un formulario o un `fetch`
/// de otro origen no pueden ponerla sin preflight CORS, y podpot no
/// concede CORS a nadie.
pub const CABECERA_CSRF: &str = "x-podpot-request";

/// El valor que tiene que traer [`CABECERA_CSRF`].
pub const VALOR_CSRF: &str = "1";

/// El cuerpo máximo de una petición a la API: 1 MiB.
///
/// Lo que la API recibe fuera del editor es pequeño; 1 MiB sobra y
/// acota lo que una petición puede hacer leer al proceso.
pub const LIMITE_CUERPO: usize = 1024 * 1024;

/// El cuerpo máximo de una ruta del editor: 6 MiB más 64 KiB.
///
/// Es el sobre exacto de un contenido de 1 MiB en JSON en el peor caso
/// de escape —cada carácter de control viaja como seis bytes— para
/// que ningún archivo dentro del límite de edición se quede fuera por
/// la codificación. El límite de contenido de 1 MiB se comprueba tras
/// deserializar; este solo acota lo que la petición hace leer.
pub const LIMITE_CUERPO_EDITOR: usize = 6 * 1024 * 1024 + 64 * 1024;

/// La CSP del panel y de la API.
///
/// Ant Design inyecta estilos inline —de ahí `unsafe-inline` solo en
/// `style-src`—, pero ni script inline ni `eval`: el tema inicial se
/// fija desde `theme-init.js`, un archivo propio. `frame-ancestors
/// 'none'` es la protección de framing; no hay cabecera
/// `X-Frame-Options` aparte porque la CSP ya lo dice mejor.
const CSP: &str = "default-src 'self'; script-src 'self'; \
                   style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; \
                   font-src 'self' data:; connect-src 'self'; object-src 'none'; \
                   base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

/// Las capacidades del navegador que el panel no usa, apagadas.
const PERMISSIONS_POLICY: &str = "camera=(), microphone=(), geolocation=(), payment=()";

/// HSTS: un año, sin `includeSubDomains` —el resto del dominio es del
/// operador, no de podpot—.
const HSTS: &str = "max-age=31536000";

/// La capa global: Host permitido, cuerpo de la API acotado y cabeceras.
///
/// El orden importa: primero el Host —un host ajeno no toca ni el
/// cuerpo—, después el límite y al final las cabeceras sobre la
/// respuesta, sea rechazo propio, error de negocio, panel o SSE.
pub async fn global(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let hsts = state.config.redirect_es_https();

    if !host_permitido(&state, request.headers()) {
        return con_cabeceras(
            AppError::HostNotAllowed("el host de la petición no está permitido".to_owned())
                .into_response(),
            hsts,
        );
    }

    let request = match limitar_cuerpo(request).await {
        Ok(request) => request,
        Err(error) => return con_cabeceras(error.into_response(), hsts),
    };

    con_cabeceras(next.run(request).await, hsts)
}

/// La capa de mutaciones y SSE: CSRF, Origin y Sec-Fetch-Site.
///
/// En una mutación exige [`CABECERA_CSRF`] y, si vienen, un `Origin`
/// permitido y un `Sec-Fetch-Site` de mismo origen. En un GET —los
/// canales SSE— solo juzga el `Origin` si viene: `EventSource` no puede
/// poner cabeceras personalizadas, y un GET no muta.
pub async fn mutacion_o_sse(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let es_mutacion = matches!(
        *request.method(),
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );
    let cabeceras = request.headers();

    if es_mutacion {
        let csrf = cabeceras
            .get(CABECERA_CSRF)
            .and_then(|valor| valor.to_str().ok())
            .map(str::trim);

        if csrf != Some(VALOR_CSRF) {
            return Err(AppError::CsrfRejected(
                "la mutación no trae la cabecera CSRF".to_owned(),
            ));
        }

        if let Some(sitio) = cabeceras
            .get("sec-fetch-site")
            .and_then(|valor| valor.to_str().ok())
            .map(|valor| valor.trim().to_lowercase())
            && sitio != "same-origin"
            && sitio != "none"
        {
            return Err(AppError::CsrfRejected(
                "la mutación viene de otro sitio".to_owned(),
            ));
        }
    }

    if let Some(origin) = cabeceras.get(header::ORIGIN)
        && !origin_permitido(&state, origin.to_str().unwrap_or_default())
    {
        return Err(AppError::OriginNotAllowed(
            "el origen de la petición no está permitido".to_owned(),
        ));
    }

    Ok(next.run(request).await)
}

/// Pone las cabeceras de seguridad, sobrescribiendo lo que hubiera.
///
/// Sobrescribir y no solo añadir: si una ruta o el servicio de ficheros
/// pusiera una CSP distinta, la que vale es la de la casa.
fn con_cabeceras(mut respuesta: Response, hsts: bool) -> Response {
    let cabeceras = respuesta.headers_mut();

    cabeceras.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CSP),
    );
    cabeceras.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    cabeceras.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    cabeceras.insert(
        "permissions-policy",
        HeaderValue::from_static(PERMISSIONS_POLICY),
    );

    if hsts {
        cabeceras.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static(HSTS),
        );
    }

    respuesta
}

/// Acota el cuerpo de las peticiones a la API.
///
/// Se lee en la capa —y no se deja al extractor— para que el `413`
/// lleve la envoltura también cuando el cuerpo viene troceado sin
/// `Content-Length`. Fuera de `/api/v1` no se toca el cuerpo: el panel
/// no recibe mutaciones. Las rutas del editor llevan su límite propio
/// —[`LIMITE_CUERPO_EDITOR`]— porque un contenido de 1 MiB en JSON no
/// cabe en el general; el resto sigue en [`LIMITE_CUERPO`]. La
/// coincidencia es por el prefijo exacto de las rutas del editor, sin
/// ensanchar el límite a rutas vecinas.
async fn limitar_cuerpo(request: Request) -> Result<Request, AppError> {
    let ruta = request.uri().path();
    if ruta != "/api/v1" && !ruta.starts_with("/api/v1/") {
        return Ok(request);
    }

    let limite = if ruta == "/api/v1/editor" || ruta.starts_with("/api/v1/editor/") {
        LIMITE_CUERPO_EDITOR
    } else {
        LIMITE_CUERPO
    };

    if let Some(longitud) = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|valor| valor.to_str().ok())
        .and_then(|valor| valor.trim().parse::<usize>().ok())
        && longitud > limite
    {
        return Err(cuerpo_demasiado_grande(limite));
    }

    let (partes, cuerpo) = request.into_parts();
    let bytes = axum::body::to_bytes(cuerpo, limite)
        .await
        .map_err(|_| cuerpo_demasiado_grande(limite))?;

    Ok(Request::from_parts(partes, Body::from(bytes)))
}

/// El `413` de la casa, con su envoltura y el límite que se pasó.
fn cuerpo_demasiado_grande(limite: usize) -> AppError {
    AppError::PayloadTooLarge(format!(
        "el cuerpo de la petición supera el límite de {limite} bytes"
    ))
}

/// Si el `Host` de la petición está permitido.
///
/// Exactamente uno y bien formado: ausente, repetido o malformado no
/// pasa. Vale un host de la lista o un loopback con el puerto de
/// escucha o sin puerto —el healthcheck local pasa aunque el host
/// público sea otro—.
fn host_permitido(state: &AppState, cabeceras: &HeaderMap) -> bool {
    let mut hosts = cabeceras.get_all(header::HOST).iter();
    let Some(host) = hosts.next() else {
        return false;
    };
    if hosts.next().is_some() {
        return false;
    }

    let Ok(host) = host.to_str() else {
        return false;
    };
    let Some((nombre, puerto)) = partir_host_puerto(host) else {
        return false;
    };

    if es_loopback(&nombre) {
        return puerto.is_none() || puerto == Some(state.config.bind_address.port());
    }

    en_lista(state, &nombre, puerto, None)
}

/// Si el `Origin` está permitido: `http(s)://host[:puerto]` y nada más.
///
/// Sin credenciales, sin ruta y sin `null`: lo que un navegador manda
/// como origen serializado, o no pasa. El puerto loopback no se
/// contrasta con el de escucha —en desarrollo el panel vive en el
/// puerto de Vite y el proxy reescribe el `Host`, no el `Origin`—; un
/// origen loopback ya es local, y lo que se corta es el de internet.
fn origin_permitido(state: &AppState, origin: &str) -> bool {
    let Some((esquema, autoridad)) = origin.split_once("://") else {
        return false;
    };
    let esquema = esquema.to_lowercase();
    if esquema != "http" && esquema != "https" {
        return false;
    }
    if autoridad.is_empty()
        || autoridad.contains(['/', '?', '#', '@'])
        || autoridad
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }

    let Some((nombre, puerto)) = partir_host_puerto(autoridad) else {
        return false;
    };

    if es_loopback(&nombre) {
        return true;
    }

    en_lista(state, &nombre, puerto, Some(&esquema))
}

/// Si un host casa con `PODPOT_ALLOWED_HOSTS`.
///
/// Una entrada sin puerto casa con el puerto por defecto del esquema
/// —o, sin esquema conocido como en `Host`, con 80/443 o sin puerto,
/// que es lo que un navegador escribe tras un proxy—; una entrada con
/// puerto exige ese puerto efectivo.
fn en_lista(state: &AppState, nombre: &str, puerto: Option<u16>, esquema: Option<&str>) -> bool {
    state.config.allowed_hosts().iter().any(|permitido| {
        let Some((host, puerto_permitido)) = partir_host_puerto(permitido) else {
            return false;
        };
        if host != nombre {
            return false;
        }

        match (puerto_permitido, puerto, esquema) {
            (Some(exigido), Some(traido), _) => exigido == traido,
            (Some(exigido), None, Some(esquema)) => exigido == puerto_por_defecto(esquema),
            (Some(exigido), None, None) => exigido == 80 || exigido == 443,
            (None, Some(traido), Some(esquema)) => traido == puerto_por_defecto(esquema),
            (None, Some(traido), None) => traido == 80 || traido == 443,
            (None, None, _) => true,
        }
    })
}

/// El puerto que un esquema omite al escribir la URL.
fn puerto_por_defecto(esquema: &str) -> u16 {
    if esquema == "https" { 443 } else { 80 }
}

/// Si un nombre de host ya normalizado es loopback.
///
/// `localhost` cuenta aquí —es un nombre que el navegador resuelve a
/// loopback— y también cualquier IP loopback, no solo `127.0.0.1`.
fn es_loopback(nombre: &str) -> bool {
    let sin_corchetes = nombre
        .strip_prefix('[')
        .and_then(|resto| resto.strip_suffix(']'))
        .unwrap_or(nombre);

    sin_corchetes == "localhost"
        || sin_corchetes
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode, header};

    use crate::test_support::{
        body_json, cookie_de_sesion, entorno, entorno_con_panel, entorno_oidc,
        entorno_oidc_con_hosts, header_texto, peticion_con_cabeceras, peticion_cruda_con_cabeceras,
    };

    const HOST_LOCAL: (&str, &str) = ("host", "127.0.0.1:8080");
    const CSRF: (&str, &str) = ("x-podpot-request", "1");

    /// Escenario «Mutación sin cabecera CSRF»: `403` y no se ejecuta —la
    /// unidad no se acciona—; con cabecera, ejecuta.
    #[tokio::test]
    async fn mutacion_sin_cabecera_csrf_no_se_ejecuta() {
        let entorno = entorno().await;

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot-demo-web.container/start",
            &[HOST_LOCAL],
            None,
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::FORBIDDEN);
        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "csrf_rejected");

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot-demo-web.container/start",
            &[HOST_LOCAL, CSRF],
            None,
        )
        .await;
        assert_ne!(
            respuesta.status(),
            StatusCode::FORBIDDEN,
            "con la cabecera la mutación tiene que llegar a negocio"
        );
    }

    /// Escenario «Logout sin cabecera CSRF»: no borra la sesión; con
    /// cabecera, sí.
    #[tokio::test]
    async fn logout_sin_cabecera_csrf_no_borra_la_sesion() {
        let entorno = entorno_oidc().await;
        let cookie = cookie_de_sesion();

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/auth/logout",
            &[HOST_LOCAL, ("cookie", &cookie)],
            None,
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::FORBIDDEN);
        assert!(
            header_texto(&respuesta, header::SET_COOKIE).is_none(),
            "sin cabecera CSRF el logout no puede borrar la cookie"
        );

        // La sesión sigue viva tras el intento.
        let (status, _) = peticion_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/auth/session",
            &[HOST_LOCAL, ("cookie", &cookie)],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "la sesión tiene que seguir viva");

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/auth/logout",
            &[HOST_LOCAL, CSRF, ("cookie", &cookie)],
            None,
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        assert!(
            header_texto(&respuesta, header::SET_COOKIE).is_some(),
            "con cabecera el logout borra la cookie"
        );
    }

    /// Escenario «Host ajeno»: `403` en API, panel y salud; el permitido
    /// y el healthcheck loopback pasan.
    #[tokio::test]
    async fn host_ajeno_da_403_en_api_panel_y_salud() {
        let panel = tempfile::tempdir().expect("directorio temporal");
        std::fs::write(panel.path().join("index.html"), "<title>podpot</title>")
            .expect("index de prueba");
        let entorno = entorno_con_panel(panel.path()).await;

        for ruta in ["/api/v1/health", "/api/v1/model", "/"] {
            let (status, cuerpo) = peticion_con_cabeceras(
                &entorno.app(),
                Method::GET,
                ruta,
                &[("host", "ajeno.example.test")],
                None,
            )
            .await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{ruta}");
            assert_eq!(cuerpo["error"]["code"], "host_not_allowed", "{ruta}");
        }

        // Sin Host tampoco pasa.
        let (status, _) =
            peticion_con_cabeceras(&entorno.app(), Method::GET, "/api/v1/health", &[], None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        // Loopback con el puerto de escucha, sin puerto y como localhost.
        for host in [
            "127.0.0.1:8080",
            "127.0.0.1",
            "localhost:8080",
            "[::1]:8080",
        ] {
            let (status, _) = peticion_con_cabeceras(
                &entorno.app(),
                Method::GET,
                "/api/v1/health",
                &[("host", host)],
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{host}");
        }

        // Loopback con otro puerto no es este panel.
        let (status, _) = peticion_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/health",
            &[("host", "127.0.0.1:9999")],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    /// Con hosts configurados manda la lista, y el healthcheck loopback
    /// sigue pasando aunque el host público sea otro.
    #[tokio::test]
    async fn con_hosts_configurados_manda_la_lista_y_loopback_pasa() {
        let entorno = entorno_oidc_con_hosts(
            "podpot.example.test",
            "https://podpot.example.test/api/v1/auth/callback",
        )
        .await;

        for host in ["podpot.example.test", "podpot.example.test:443"] {
            let (status, _) = peticion_con_cabeceras(
                &entorno.app(),
                Method::GET,
                "/api/v1/health",
                &[("host", host)],
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{host}");
        }

        let (status, _) = peticion_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/health",
            &[HOST_LOCAL],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "el healthcheck loopback pasa");

        let (status, cuerpo) = peticion_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/health",
            &[("host", "otro.example.test")],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cuerpo["error"]["code"], "host_not_allowed");
    }

    /// Escenario «Origin ajeno en mutación o SSE»: `403`; el permitido
    /// pasa y sin Origin pero con CSRF también.
    #[tokio::test]
    async fn origin_ajeno_en_mutacion_y_sse_da_403() {
        let entorno = entorno_oidc().await;
        let cookie = cookie_de_sesion();

        let (status, cuerpo) = peticion_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot-demo-web.container/start",
            &[
                HOST_LOCAL,
                CSRF,
                ("cookie", &cookie),
                ("origin", "https://ajeno.example.test"),
            ],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cuerpo["error"]["code"], "origin_not_allowed");

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/stream",
            &[
                HOST_LOCAL,
                ("cookie", &cookie),
                ("origin", "https://ajeno.example.test"),
            ],
            None,
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::FORBIDDEN);
        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "origin_not_allowed");

        // Origin loopback de desarrollo —otro puerto, el de Vite— pasa.
        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/stream",
            &[
                HOST_LOCAL,
                ("cookie", &cookie),
                ("origin", "http://localhost:5173"),
            ],
            None,
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::OK);

        // Sin Origin pero con CSRF, la mutación de línea de comandos pasa.
        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot-demo-web.container/start",
            &[HOST_LOCAL, CSRF, ("cookie", &cookie)],
            None,
        )
        .await;
        assert_ne!(respuesta.status(), StatusCode::FORBIDDEN);
    }

    /// `Sec-Fetch-Site` cruzado en una mutación se rechaza como CSRF
    /// aunque traiga la cabecera.
    #[tokio::test]
    async fn sec_fetch_site_cruzado_se_rechaza() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot-demo-web.container/start",
            &[HOST_LOCAL, CSRF, ("sec-fetch-site", "cross-site")],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cuerpo["error"]["code"], "csrf_rejected");
    }

    /// Escenario «Cabeceras de seguridad»: en API, error, panel y SSE;
    /// HSTS solo con redirect HTTPS.
    #[tokio::test]
    async fn cabeceras_de_seguridad_en_toda_respuesta() {
        let panel = tempfile::tempdir().expect("directorio temporal");
        std::fs::write(panel.path().join("index.html"), "<title>podpot</title>")
            .expect("index de prueba");
        let entorno = entorno_con_panel(panel.path()).await;

        for ruta in ["/api/v1/health", "/api/v1/no-existe", "/"] {
            let respuesta = peticion_cruda_con_cabeceras(
                &entorno.app(),
                Method::GET,
                ruta,
                &[HOST_LOCAL],
                None,
            )
            .await;
            let csp = header_texto(&respuesta, header::CONTENT_SECURITY_POLICY).unwrap_or_default();
            assert!(csp.contains("default-src 'self'"), "{ruta}: {csp}");
            assert!(csp.contains("frame-ancestors 'none'"), "{ruta}: {csp}");
            assert!(!csp.contains("script-src 'self' 'unsafe-inline'"), "{ruta}");
            assert_eq!(
                header_texto(&respuesta, header::X_CONTENT_TYPE_OPTIONS).as_deref(),
                Some("nosniff"),
                "{ruta}"
            );
            assert_eq!(
                header_texto(&respuesta, header::REFERRER_POLICY).as_deref(),
                Some("no-referrer"),
                "{ruta}"
            );
            assert!(
                header_texto(&respuesta, header::STRICT_TRANSPORT_SECURITY).is_none(),
                "sin redirect HTTPS no hay HSTS: {ruta}"
            );
        }

        // También en el SSE y en el rechazo por Host.
        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/stream",
            &[HOST_LOCAL],
            None,
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        assert!(
            header_texto(&respuesta, header::CONTENT_SECURITY_POLICY).is_some(),
            "el SSE lleva cabeceras"
        );

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/health",
            &[("host", "ajeno.example.test")],
            None,
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::FORBIDDEN);
        assert!(
            header_texto(&respuesta, header::CONTENT_SECURITY_POLICY).is_some(),
            "el rechazo por Host lleva cabeceras"
        );

        // Con redirect HTTPS, HSTS.
        let entorno = entorno_oidc_con_hosts(
            "podpot.example.test",
            "https://podpot.example.test/api/v1/auth/callback",
        )
        .await;
        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/health",
            &[("host", "podpot.example.test")],
            None,
        )
        .await;
        assert_eq!(
            header_texto(&respuesta, header::STRICT_TRANSPORT_SECURITY).as_deref(),
            Some("max-age=31536000")
        );
    }

    /// Escenario «Cuerpo demasiado grande»: `413` con envoltura.
    #[tokio::test]
    async fn cuerpo_mayor_de_1_mib_da_413_con_envoltura() {
        let entorno = entorno().await;
        let grande = "x".repeat(super::LIMITE_CUERPO + 1);

        let (status, cuerpo) = peticion_con_cabeceras(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/web/start",
            &[HOST_LOCAL, CSRF, ("content-type", "application/json")],
            Some(grande),
        )
        .await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(cuerpo["error"]["code"], "payload_too_large");
    }

    /// La salud mínima: estado y modo, sin versión ni bind.
    #[tokio::test]
    async fn la_salud_no_publica_version_ni_bind() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion_con_cabeceras(
            &entorno.app(),
            Method::GET,
            "/api/v1/health",
            &[HOST_LOCAL],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["status"], "ok");
        assert_eq!(cuerpo["data"]["auth_mode"], "disabled");
        assert!(cuerpo["data"].get("version").is_none(), "{cuerpo}");
        assert!(cuerpo["data"].get("bind_address").is_none(), "{cuerpo}");
    }
}
