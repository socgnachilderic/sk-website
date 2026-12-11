use leptos::prelude::*;
use leptos_icons::Icon;

struct SocialLink {
    label: &'static str,
    href: &'static str,
    icon: icondata::Icon,
}

const SOCIAL_LINKS: [SocialLink; 5] = [
    SocialLink {
        label: "Facebook",
        href: "https://www.google.com",
        icon: icondata::IoLogoFacebook,
    },
    SocialLink {
        label: "Twitter",
        href: "https://twitter.com/c_childeric",
        icon: icondata::IoLogoTwitter,
    },
    SocialLink {
        label: "LinkedIn",
        href: "https://www.linkedin.com/in/childeric-socgna-kouyem-2690b3159",
        icon: icondata::IoLogoLinkedin,
    },
    SocialLink {
        label: "GitHub",
        href: "https://github.com/socgnachilderic",
        icon: icondata::IoLogoGithub,
    },
    SocialLink {
        label: "GitLab",
        href: "https://gitlab.com/socgnachilderic",
        icon: icondata::IoLogoGitlab,
    },
];

/// Links to the owner's social profiles. The colour comes from `class`.
#[component]
pub(crate) fn SocialIcons(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <ul class=format!("flex max-w-[180px] justify-between text-[18px] {class}")>
            {SOCIAL_LINKS
                .iter()
                .map(|link| {
                    view! {
                        <li>
                            <a href=link.href target="_blank" rel="noopener noreferrer" aria-label=link.label>
                                <Icon icon=link.icon />
                            </a>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
