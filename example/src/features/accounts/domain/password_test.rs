use super::*;

#[test]
fn a_hash_verifies_its_own_password_only() {
    let hash = hash("correct horse battery").unwrap();

    assert!(verify("correct horse battery", &hash));
    assert!(!verify("wrong horse battery", &hash));
}

#[test]
fn the_same_password_hashes_differently_each_time() {
    assert_ne!(
        hash("correct horse battery").unwrap(),
        hash("correct horse battery").unwrap()
    );
}

#[test]
fn a_short_password_is_refused_on_the_password_field() {
    assert_eq!(
        acceptable("short").unwrap_err().for_field("password").len(),
        1
    );
    assert!(acceptable("long enough now").is_ok());
}

#[test]
fn the_nobody_hash_is_a_real_hash_with_the_default_cost() {
    let phc = Phc::new(NOBODY).unwrap();

    assert_eq!(phc.algorithm.as_str(), "argon2id");
    assert!(!verify("anything", &PasswordHash(NOBODY.to_string())));
}
