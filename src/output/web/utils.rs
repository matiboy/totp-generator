use actix_web::{http::header::Accept, mime, HttpResponse, HttpResponseBuilder};

use crate::totp::Totp;

pub fn plain_text_response(mut resp: HttpResponseBuilder, totp: Totp) -> HttpResponse {
    resp.content_type("text/plain")
        .body(format!("{}\n", totp.token))
}

pub fn accept_contains_json(accept: &Accept) -> bool {
    accept.0.iter().any(|qi| {
        let mime = &qi.item;
        mime.type_() == mime::APPLICATION && mime.subtype() == mime::JSON
    })
}

