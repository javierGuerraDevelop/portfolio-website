use serde::{Deserialize, Serialize};
use serde_json::Value;

const MAX_NAME_LEN: usize = 100;
const MAX_EMAIL_LEN: usize = 254;
const MAX_LOCAL_PART_LEN: usize = 64;
const MAX_DOMAIN_LABEL_LEN: usize = 63;
const MAX_SUBJECT_LEN: usize = 150;
const MAX_MESSAGE_LEN: usize = 5000;
const MAX_WEBSITE_LEN: usize = 200;

/// Payload returned by `GET /api/health`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthStatus {
    pub status: String,
}

/// Skill category displayed on the About page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Skill {
    pub category: String,
    pub items: Vec<String>,
}

/// Social profile link displayed across the portfolio.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SocialLink {
    pub name: String,
    pub url: String,
    pub icon: String,
}

/// Work history entry displayed on the About page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub company: String,
    pub position: String,
    pub start_date: String,
    pub end_date: String,
    pub description: String,
    pub highlights: Vec<String>,
}

/// Education history entry displayed on the About page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct School {
    pub institution: String,
    pub degree: String,
    pub field: String,
    pub start_year: String,
    pub end_year: String,
}

/// Portfolio profile payload matching `Profile` in `frontend/src/types/index.ts`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
    pub title: String,
    pub email: String,
    pub location: String,
    pub bio: String,
    pub short_bio: String,
    pub skills: Vec<Skill>,
    pub social_links: Vec<SocialLink>,
    pub experience: Vec<Job>,
    pub education: Vec<School>,
}

/// GitHub repository payload matching `Repository` in `frontend/src/types/index.ts`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Repository {
    pub id: i64,
    pub name: String,
    pub full_name: String,
    pub description: Option<String>,
    pub html_url: String,
    pub clone_url: String,
    pub language: Option<String>,
    pub stargazers_count: i64,
    pub forks_count: i64,
    pub watchers_count: i64,
    pub open_issues_count: i64,
    pub topics: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub pushed_at: String,
    pub fork: bool,
    pub archived: bool,
    pub homepage: Option<String>,
}

/// Validated contact form submission with trimmed `name` and `message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactRequest {
    pub name: String,
    pub email: String,
    pub subject: String,
    pub message: String,
    pub website: Option<String>,
}

/// Validates a parsed JSON body against the frozen contact request contract.
pub fn parse_and_validate_contact(value: &Value) -> Result<ContactRequest, Vec<&'static str>> {
    let Some(object) = value.as_object() else {
        return Err(vec!["body"]);
    };

    let mut invalid_fields = Vec::new();

    let name = match object.get("name").and_then(Value::as_str) {
        Some(raw) => {
            let trimmed = raw.trim();
            let len = trimmed.chars().count();
            if len == 0 || len > MAX_NAME_LEN {
                invalid_fields.push("name");
                String::new()
            } else {
                trimmed.to_owned()
            }
        }
        None => {
            invalid_fields.push("name");
            String::new()
        }
    };

    let email = match object.get("email").and_then(Value::as_str) {
        Some(raw) if raw.chars().count() <= MAX_EMAIL_LEN && is_valid_email(raw) => raw.to_owned(),
        _ => {
            invalid_fields.push("email");
            String::new()
        }
    };

    let subject = match object.get("subject").and_then(Value::as_str) {
        Some(raw) if raw.chars().count() <= MAX_SUBJECT_LEN => raw.to_owned(),
        _ => {
            invalid_fields.push("subject");
            String::new()
        }
    };

    let message = match object.get("message").and_then(Value::as_str) {
        Some(raw) => {
            let trimmed = raw.trim();
            let len = trimmed.chars().count();
            if len == 0 || len > MAX_MESSAGE_LEN {
                invalid_fields.push("message");
                String::new()
            } else {
                trimmed.to_owned()
            }
        }
        None => {
            invalid_fields.push("message");
            String::new()
        }
    };

    let website = match object.get("website") {
        None => None,
        Some(Value::String(raw)) if raw.chars().count() <= MAX_WEBSITE_LEN => Some(raw.clone()),
        Some(_) => {
            invalid_fields.push("website");
            None
        }
    };

    if !invalid_fields.is_empty() {
        return Err(invalid_fields);
    }

    Ok(ContactRequest {
        name,
        email,
        subject,
        message,
        website,
    })
}

/// Validates email syntax using standard local-part and domain label constraints.
pub fn is_valid_email(email: &str) -> bool {
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };

    if local.is_empty()
        || local.len() > MAX_LOCAL_PART_LEN
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
    {
        return false;
    }

    let local_valid = local
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'\'' | b'+' | b'-' | b'.'));
    if !local_valid {
        return false;
    }

    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return false;
    }

    let labels_valid = labels.iter().all(|label| {
        !label.is_empty()
            && label.len() <= MAX_DOMAIN_LABEL_LEN
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && label
                .bytes()
                .next()
                .is_some_and(|b| b.is_ascii_alphanumeric())
            && label
                .bytes()
                .last()
                .is_some_and(|b| b.is_ascii_alphanumeric())
    });
    if !labels_valid {
        return false;
    }

    labels
        .last()
        .is_some_and(|tld| tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{is_valid_email, parse_and_validate_contact};

    #[test]
    fn validates_email_addresses() {
        assert!(is_valid_email("jane@example.com"));
        assert!(is_valid_email("user.name+tag@sub.example.co.uk"));
        assert!(is_valid_email("Jane_123@Example.ORG"));

        assert!(!is_valid_email("nope"));
        assert!(!is_valid_email("a@b"));
        assert!(!is_valid_email("a@b.c"));
        assert!(!is_valid_email("@example.com"));
        assert!(!is_valid_email("a@.example.com"));
        assert!(!is_valid_email("a..b@example.com"));
        assert!(!is_valid_email("a b@example.com"));
        assert!(!is_valid_email("jane@example.com "));
    }

    #[test]
    fn enforces_contact_field_bounds_and_types() {
        let non_object = parse_and_validate_contact(&json!("hello"));
        assert_eq!(non_object, Err(vec!["body"]));

        let long_name = "a".repeat(101);
        let long_subject = "s".repeat(151);
        let long_message = "m".repeat(5001);
        let long_website = "w".repeat(201);
        let too_long = parse_and_validate_contact(&json!({
            "name": long_name,
            "email": "jane@example.com",
            "subject": long_subject,
            "message": long_message,
            "website": long_website
        }));
        assert_eq!(too_long, Err(vec!["name", "subject", "message", "website"]));

        let valid_empty_subject = parse_and_validate_contact(&json!({
            "name": "  Jane  ",
            "email": "jane@example.com",
            "subject": "",
            "message": "  Hello  "
        }))
        .expect("empty subject must be allowed");
        assert_eq!(valid_empty_subject.name, "Jane");
        assert_eq!(valid_empty_subject.subject, "");
        assert_eq!(valid_empty_subject.message, "Hello");
        assert_eq!(valid_empty_subject.website, None);
    }
}
