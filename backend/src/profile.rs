use crate::models::{Profile, Skill, SocialLink};

/// Returns the static portfolio profile content served by `GET /api/profile`.
pub fn default_profile() -> Profile {
    let short_bio = "Systems software engineer with a foundation in low-level, high-performance modern C++, transitioning to Rust for memory safety, fearless concurrency, and reliable backend services.";
    let bio = "Systems software engineer with a background in low-level, high-performance computing using modern C++. I focus on deterministic performance, memory layout, and clean abstractions close to the hardware.\n\nI am deliberately transitioning my systems and backend work to Rust—bringing compile-time memory safety, fearless concurrency, and expressive type guarantees to network services, developer tooling, and performance-critical software.";

    Profile {
        name: "Javier Guerra".to_owned(),
        title: "Systems Software Engineer".to_owned(),
        email: "guerrajavierswe@att.net".to_owned(),
        location: "United States".to_owned(),
        bio: bio.to_owned(),
        short_bio: short_bio.to_owned(),
        skills: vec![
            Skill {
                category: "Systems & Languages".to_owned(),
                items: vec![
                    "C++".to_owned(),
                    "Rust".to_owned(),
                    "C".to_owned(),
                    "TypeScript".to_owned(),
                ],
            },
            Skill {
                category: "Backend & Concurrency".to_owned(),
                items: vec![
                    "Axum".to_owned(),
                    "Tokio".to_owned(),
                    "Linux".to_owned(),
                    "Async & Multithreaded Systems".to_owned(),
                    "REST & GraphQL APIs".to_owned(),
                ],
            },
            Skill {
                category: "Tooling & Infrastructure".to_owned(),
                items: vec![
                    "Cargo".to_owned(),
                    "CMake".to_owned(),
                    "Docker".to_owned(),
                    "Nginx".to_owned(),
                    "Git".to_owned(),
                    "React".to_owned(),
                ],
            },
        ],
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
