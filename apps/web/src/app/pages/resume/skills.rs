use leptos::prelude::*;

use crate::app::routes::Detail;
use crate::features::resume::{SkillGroupView, SkillView};
use crate::i18n::{t_string, use_i18n};

/// The skills by group; those shown by projects lead to them.
#[component]
pub(super) fn Skills(groups: Vec<SkillGroupView>) -> impl IntoView {
    let i18n = use_i18n();
    (!groups.is_empty()).then(|| {
        view! {
            <section class="resume-section" id="skills" aria-labelledby="skills-title">
                <h2 id="skills-title">{move || t_string!(i18n, resume.skills)}</h2>
                <dl class="resume-skills">
                    {groups.into_iter().map(|group| view! {
                        <div class="resume-skill-group">
                            <dt>{group.name}</dt>
                            <dd>
                                <ul>{group.skills.into_iter().map(|skill| view! { <Skill skill /> }).collect_view()}</ul>
                            </dd>
                        </div>
                    }).collect_view()}
                </dl>
            </section>
        }
    })
}

#[component]
fn Skill(skill: SkillView) -> impl IntoView {
    let i18n = use_i18n();
    let SkillView {
        slug,
        name,
        level,
        technology,
    } = skill;
    let level = level.map(|level| view! { <small>{level}</small> });
    view! {
        <li id=format!("skill-{slug}")>
            {match technology {
                Some(technology) => view! {
                    <a href=move || Detail::Technology.path(i18n.get_locale(), &technology)>{name}</a>
                }.into_any(),
                None => name.into_any(),
            }}
            {level}
        </li>
    }
}
