//! The shared list of free email domains.

use fita_pack::free_email_domains;

#[test]
fn free_email_domains_are_sorted_lowercase_domains() {
    let domains: Vec<&str> = free_email_domains().collect();
    assert!(domains.len() >= 40, "{}", domains.len());
    assert!(domains.contains(&"gmail.com") && domains.contains(&"telefonica.net"));
    assert!(
        domains.windows(2).all(|pair| pair[0] < pair[1]),
        "sorted and unique"
    );
    for domain in domains {
        assert_eq!(domain, domain.to_lowercase());
        assert!(domain.contains('.') && !domain.contains(' '), "{domain}");
    }
}
