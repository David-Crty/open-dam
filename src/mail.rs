use laravel::mail::Mailable;
use serde::Serialize;

#[derive(Mailable, Serialize)]
#[mail(subject = "You've been invited to Open DAM", view = "mail.invitation")]
pub struct InvitationMail {
    pub inviter: String,
    pub organization: String,
    pub url: String,
    pub days: i64,
}
