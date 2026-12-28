use crate::{
    Pick, Pour,
    brand::*,
    library,
    view::{button, field_rule, link, radio},
};
use rune::{El, TextEdit, Tx, col, row, text_input};
use std::sync::Arc;

pub struct Form {
    session: Arc<()>,
    target: String,
    hash: String,
    reason: &'static str,
    details: TextEdit,
    contact: TextEdit,
    sending: bool,
    receipt: Option<String>,
    error: Option<String>,
}

impl Form {
    fn invalid(&self) -> Option<&'static str> {
        if self.details.text.len() > 4096 || self.contact.text.len() > 320 {
            Some("Use up to 4,096 bytes for details and 320 for a return address.")
        } else if matches!(self.reason, "credit" | "copyright") && self.details.text.trim().is_empty() {
            Some("Include the original work or the correction needed.")
        } else {
            None
        }
    }
}

fn send(s: &mut Pour, tx: &mut Tx) {
    let Some(form) = s.pictures.report.as_mut() else { return };
    if form.sending || form.receipt.is_some() {
        return;
    }
    if let Some(reason) = form.invalid() {
        form.error = Some(reason.into());
        tx.focus("report-details", false);
        return;
    }
    form.sending = true;
    form.error = None;
    let session = form.session.clone();
    let (target, hash, reason) = (form.target.clone(), form.hash.clone(), form.reason);
    let (details, contact) = (form.details.text.trim().to_owned(), form.contact.text.trim().to_owned());
    let (socket, handle) = (s.socket.clone(), s.handle.clone());
    std::thread::spawn(move || {
        let mut args = vec!["report", &target, "--hash", &hash, "--reason", reason];
        let detail_flag = format!("--details={details}");
        let contact_flag = format!("--contact={contact}");
        if !details.is_empty() {
            args.push(&detail_flag);
        }
        if !contact.is_empty() {
            args.push(&contact_flag);
        }
        let result = library::call(&socket, &args).and_then(|reply| {
            reply["id"]
                .as_str()
                .filter(|id| reply["status"] == "received" && id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
                .map(str::to_owned)
                .ok_or_else(|| "Receipt unavailable. Check your connection.".to_string())
        });
        handle.update(move |s, tx| {
            let Some(form) = s.pictures.report.as_mut().filter(|f| Arc::ptr_eq(&session, &f.session)) else { return };
            form.sending = false;
            match result {
                Ok(id) => {
                    form.receipt = Some(id);
                    form.details = TextEdit::new("");
                    form.contact = TextEdit::new("");
                    tx.focus("report-done", false);
                }
                Err(message) => form.error = Some(message),
            }
            tx.instant();
        });
    });
}

fn close(s: &mut Pour, tx: &mut Tx) {
    s.pictures.report = None;
    tx.focus("report-open", tx.by_keys());
}

pub fn controls(s: &Pour, k: Theme, p: Pick, width: f32) -> El {
    let board = s.group(p);
    let item = s.item(p);
    let target = format!("@{}/{}/{}", board.owner, board.slug, item.id);
    let hash = item.hash.clone();
    let Some(form) = s.pictures.report.as_ref().filter(|f| f.hash == hash && f.target == target) else {
        return link(k, "report-open", "Report image", false, move |s, tx| {
            s.pictures.report = Some(Form {
                session: Arc::new(()),
                target: target.clone(),
                hash: hash.clone(),
                reason: "credit",
                details: TextEdit::new(""),
                contact: TextEdit::new(""),
                sending: false,
                receipt: None,
                error: None,
            });
            tx.focus("report-details", false);
            tx.scroll_into_view("report-send");
        })
        .justify_start();
    };
    let mut panel = col().key("image-report").gap(8.).w(width);
    if let Some(id) = &form.receipt {
        let id = id.clone();
        return panel.child(label(format!("Report received · {}", &id[..12]), "label", k.ink).key("report-receipt").role("status")).child(
            row().gap(16.).child(link(k, "report-copy", "Copy receipt", false, move |s, tx| s.copy("report-copy", id.clone(), tx))).child(link(
                k,
                "report-done",
                "Done",
                true,
                close,
            )),
        );
    }
    let option = |key: &'static str, name: &str| {
        radio(k, format!("report-{key}"), name, form.reason == key, move |s, _| {
            if let Some(f) = s.pictures.report.as_mut() {
                f.reason = key;
                f.error = None;
            }
        })
        .disabled(form.sending)
    };
    let details = text_input(&form.details, font("body"))
        .key("report-details")
        .label("Report details")
        .placeholder("Original work, correction or concern", k.soft)
        .w(width)
        .h(80.)
        .color(k.ink)
        .selection_color(k.selected)
        .return_inserts_newline(true)
        .indent_with_tab(false)
        .disabled(form.sending)
        .on_edit(|s: &mut Pour| &mut s.pictures.report.as_mut().unwrap().details)
        .on_input_change(|s: &mut Pour, _| s.pictures.report.as_mut().unwrap().error = None);
    let contact = text_input(&form.contact, font("body"))
        .key("report-contact")
        .label("Optional return address")
        .placeholder("Return address (optional)", k.soft)
        .w(width)
        .h(36.)
        .pt(8.)
        .color(k.ink)
        .selection_color(k.selected)
        .single_line()
        .disabled(form.sending)
        .on_edit(|s: &mut Pour| &mut s.pictures.report.as_mut().unwrap().contact)
        .on_input_change(|s: &mut Pour, _| s.pictures.report.as_mut().unwrap().error = None);
    panel = panel
        .child(label("Report image", "label", k.ink))
        .child(row().gap(6.).child(option("credit", "Credit")).child(option("copyright", "Copyright")))
        .child(row().gap(6.).child(option("safety", "Safety")).child(option("other", "Other")))
        .child(field_rule(details, s, k, "report-details", form.details.text.len() > 4096))
        .child(field_rule(contact, s, k, "report-contact", form.contact.text.len() > 320))
        .child(label("Sent privately to the registry for review.", "caption", k.soft).wrap().max_w(width));
    if let Some(err) = &form.error {
        panel = panel.child(label(err, "caption", k.danger).key("report-error").role("alert").max_w(width).wrap());
    }
    panel.child(
        row()
            .gap(12.)
            .center_y()
            .child(button(k, "report-send", if form.sending { "Sending…" } else { "Send report" }, true, send).disabled(form.sending))
            .child(link(k, "report-cancel", "Cancel", false, close).disabled(form.sending)),
    )
}
