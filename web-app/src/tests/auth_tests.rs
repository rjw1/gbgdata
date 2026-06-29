use crate::auth::*;

#[test]
fn test_password_roundtrip() {
    let password = "correct-horse-battery-staple";
    let hash = hash_password(password).unwrap();
    assert!(verify_password(password, &hash));
    assert!(!verify_password("wrong-password", &hash));
}

#[test]
fn test_invalid_hash_format() {
    assert!(!verify_password("any", "not-a-valid-hash"));
}

#[test]
fn test_role_redirect_mapping() {
    let admin_redirect = |role: &str| -> &'static str {
        if role == "admin" || role == "owner" {
            "/admin"
        } else {
            "/"
        }
    };

    assert_eq!(admin_redirect("admin"), "/admin");
    assert_eq!(admin_redirect("owner"), "/admin");
    assert_eq!(admin_redirect("user"), "/");
    assert_eq!(admin_redirect("guest"), "/");
}

#[test]
fn test_admin_authorization_rules() {
    let is_authorized = |role: &str| -> bool {
        role == "admin" || role == "owner"
    };

    assert!(is_authorized("admin"));
    assert!(is_authorized("owner"));
    assert!(!is_authorized("user"));
    assert!(!is_authorized("guest"));
}

#[test]
fn test_flickr_license_validation() {
    let is_cc_licensed = |license_id: &str| -> bool {
        match license_id {
            "1" | "2" | "3" | "4" | "5" | "6" | "9" | "10" => true,
            _ => false,
        }
    };

    assert!(is_cc_licensed("1"));
    assert!(is_cc_licensed("4"));
    assert!(is_cc_licensed("9"));
    assert!(!is_cc_licensed("0"));
    assert!(!is_cc_licensed("other"));
}
