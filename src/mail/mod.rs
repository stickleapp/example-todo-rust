use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Your login link")]
pub struct LoginLink {
    pub url: String,
}
