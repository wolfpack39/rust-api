use std::fmt::Display;

use crate::application::constants::{USER_ROLE_ADMIN, USER_ROLE_CUSTOMER, USER_ROLE_GUEST};

pub enum UserRole {
    Admin,
    Customer,
    Guest
}

impl Display for UserRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Admin => write!(f, "{}", USER_ROLE_ADMIN),
            Self::Customer => write!(f, "{}", USER_ROLE_CUSTOMER),
            Self::Guest => write!(f, "{}", USER_ROLE_GUEST)
        }
    }
}

pub fn containers_role_admin(roles: &str) -> bool {
    if roles.is_empty() {
        return false;
    }

    let role_admin = UserRole::Admin.to_string();
    roles.split(',').map(|x| x.trim()).any(|x| x == role_admin)
}