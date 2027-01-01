//! podpot: panel web para gestionar las **quadlets de Podman** de la instancia
//! **rootless** de systemd (`systemctl --user`).
//!
//! El crate es una biblioteca además de un binario por un motivo concreto: el
//! binario (`src/main.rs`) es sólo la composición —configuración, registro,
//! cliente de systemd, escucha— y toda la lógica vive aquí, donde las
//! pruebas pueden alcanzarla sin levantar un proceso.
//!
//! Los módulos públicos fijan el contrato de la aplicación:
//!
//! * [`consumo`] — el colector de consumo que duerme si nadie mira.
//! * [`despliegue`] — identidad propia resuelta y SELinux.
//! * [`config`] — la configuración leída del entorno y sus reglas de arranque.
//! * [`error`] — el error tipado de la aplicación y su traducción a HTTP.
//! * [`acciones`] — el registro de acciones con marca y su ventana.
//! * [`api`] — el servidor HTTP: envoltura JSON, rutas y manejadores.
//! * [`auth`] — la autenticación OIDC: sesión, flujo de entrada y *gate*.
//! * [`fanout`] — el fan-out: convierte avisos de cambio en instantáneas publicadas.
//! * [`limpieza`] — la limpieza protegida por referencias.
//! * [`modelo`] — el modelo de tres verdades: tarjetas, recursos y externos.
//! * [`podman`] — el inventario de Podman: la capa de realidad.
//! * [`quadlet`] — la creación de quadlets nuevas: dominio y escritura.
//! * [`editor`] — el guardado seguro de Quadlets como texto entero.
//! * [`trabajos`] — los trabajos de acción en memoria, con progreso.
//! * [`webhook`] — el aviso de unidad fallida y recuperación.
//! * [`state`] — el estado compartido que se inyecta en los manejadores.
//! * [`server`] — la escucha y el apagado ordenado.

#![forbid(unsafe_code)]

pub mod acciones;
pub mod ajustes;
pub mod api;
pub mod auth;
pub mod comprobacion;
pub mod config;
pub mod consumo;
pub mod despliegue;
pub mod editor;
pub mod error;
pub mod fanout;
pub mod limpieza;
pub mod modelo;
pub mod periodica;
pub mod podman;
pub mod quadlet;
pub mod registros;
pub mod secret;
pub mod server;
pub mod state;
pub mod systemd;
pub mod temporizador;
pub mod trabajos;
pub mod vigilancia;
pub mod webhook;

#[cfg(test)]
mod test_support;
