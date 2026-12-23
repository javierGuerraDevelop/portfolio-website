use crate::models::{Profile, SocialLink};

/// Returns the static portfolio profile content served by `GET /api/profile`.
pub fn default_profile() -> Profile {
    let bio = "Software engineer passionate about low-level, high-performance computing with modern C++. I build low latency software with C++ and backend services with Golang.";

    Profile {
        name: "Javier Guerra".to_owned(),
        title: "Software Engineer".to_owned(),
        email: "guerrajavierswe@att.net".to_owned(),
        location: "United States".to_owned(),
        bio: bio.to_owned(),
        short_bio: bio.to_owned(),
        skills: Vec::new(),
        social_links: vec![
            SocialLink {
                name: "GitHub".to_owned(),
                url: "https://github.com/javierGuerraDevelop".to_owned(),
                icon: "github".to_owned(),
            },
            SocialLink {
                name: "LinkedIn".to_owned(),
                url: "https://www.linkedin.com/in/javierguerradevelop/".to_owned(),
                icon: "linkedin".to_owned(),
            },
        ],
        experience: Vec::new(),
        education: Vec::new(),
    }
}
