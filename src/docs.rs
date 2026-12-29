//! OpenAPI spec for the API. Served at /api-docs (Swagger UI) and
//! /api-docs/openapi.json - point frontend codegen at the JSON.

use utoipa::{
    openapi::security::{Http, HttpAuthScheme, SecurityScheme},
    Modify, OpenApi,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "rust-web-api", version = "0.1.0", description = "Game scores API"),
    paths(
        crate::controllers::status::health,
        crate::controllers::status::status,
        crate::controllers::scores::list,
        crate::controllers::scores::create,
        crate::controllers::auth::register,
        crate::controllers::auth::verify,
        crate::controllers::auth::login,
        crate::controllers::auth::forgot,
        crate::controllers::auth::reset,
        crate::controllers::auth::current,
        crate::controllers::auth::magic_link,
        crate::controllers::auth::magic_link_verify,
        crate::controllers::auth::resend_verification_email,
    ),
    components(schemas(
        crate::controllers::status::Health,
        crate::controllers::status::Status,
        crate::models::scores::ScoreParams,
        crate::views::scores::ScoreResponse,
        crate::models::users::RegisterParams,
        crate::models::users::LoginParams,
        crate::controllers::auth::ForgotParams,
        crate::controllers::auth::ResetParams,
        crate::controllers::auth::MagicLinkParams,
        crate::controllers::auth::ResendVerificationParams,
        crate::views::auth::LoginResponse,
        crate::views::auth::CurrentResponse,
    )),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

/// Registers `bearerAuth` so protected endpoints can declare
/// `security(("bearerAuth" = []))` and Swagger UI gets an Authorize button.
struct SecurityAddon;
impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearerAuth",
                SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
            );
        }
    }
}
