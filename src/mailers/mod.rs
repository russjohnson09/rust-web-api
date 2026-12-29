pub mod auth;
pub mod resend;

use include_dir::Dir;
use loco_rs::app::AppContext;
use loco_rs::{
    mailer::{Args, Email},
    Error, Result,
};

/// Single send path for the app: Resend's REST API when an API key is
/// configured (production - Render free blocks SMTP), otherwise the
/// Loco-configured transport (mailpit in dev, in-memory stub in tests).
pub async fn send(ctx: &AppContext, email: &Email) -> Result<()> {
    let key = std::env::var("RESEND_API_KEY")
        .ok()
        .or_else(|| std::env::var("MAILER_PASSWORD").ok())
        .filter(|k| !k.is_empty());
    match key {
        Some(key) => resend::send(&key, email).await,
        None => match ctx.mailer.as_ref() {
            Some(mailer) => mailer.mail(email).await,
            None => Err(Error::string("no mail transport configured")),
        },
    }
}

/// Render a `Dir` of `.t` templates (subject/html/text) and send via
/// `send`. Mirrors `Mailer::mail_template`, which cannot be reused
/// because it hard-binds to `ctx.mailer` (SMTP).
pub async fn send_template(ctx: &AppContext, dir: &Dir<'_>, args: Args) -> Result<()> {
    send(ctx, &render_template(dir, &args)?).await
}

fn render_template(dir: &Dir<'_>, args: &Args) -> Result<Email> {
    let mut tera = tera::Tera::default();
    for file in dir.files() {
        let name = file
            .path()
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| Error::string("mail template: bad file name"))?;
        let body = file
            .contents_utf8()
            .ok_or_else(|| Error::string("mail template: not utf-8"))?;
        tera.add_raw_template(name, body)
            .map_err(|e| Error::string(&format!("mail template parse: {e}")))?;
    }
    let context = tera::Context::from_serialize(&args.locals)
        .map_err(|e| Error::string(&format!("mail template context: {e}")))?;
    let render = |name: &str| {
        tera.render(name, &context)
            .map_err(|e| Error::string(&format!("mail template render {name}: {e}")))
    };
    Ok(Email {
        to: args.to.clone(),
        from: args.from.clone(),
        reply_to: args.reply_to.clone(),
        subject: render("subject")?,
        text: render("text")?,
        html: render("html")?,
        cc: args.cc.clone(),
        bcc: args.bcc.clone(),
        headers: args.headers.clone(),
    })
}
