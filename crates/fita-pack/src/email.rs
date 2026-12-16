//! Data about email addresses every pack shares.

/// The list in `data/free_email_domains.txt`.
const FREE_EMAIL_DOMAINS: &str = include_str!("../data/free_email_domains.txt");

/// Domains of free email providers, such as `gmail.com`, in lowercase. An
/// address at one of them says nothing about the company it belongs to.
pub fn free_email_domains() -> impl Iterator<Item = &'static str> {
    FREE_EMAIL_DOMAINS
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}
