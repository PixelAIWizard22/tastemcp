//! tastemcp — design & animation taste as a computable MCP server.
//!
//! Three layers:
//! - [`knowledge`] — the embedded skill corpus, sliced and routed just-in-time;
//! - [`tokens`] — canonical easing/duration/spring values + code generators;
//! - [`rules`] — the static-analysis rule engine behind `audit_animations`.
//!
//! [`server`] exposes all of it over MCP (tools + prompts + resources).

pub mod clients;
pub mod film;
pub mod knowledge;
pub mod rules;
pub mod safety;
pub mod server;
pub mod tokens;
pub mod workflows;
