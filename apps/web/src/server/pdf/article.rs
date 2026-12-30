//! `/{lang}/articles/{slug}/pdf`, and the same for a workshop: the writing
//! as a PDF, in the language of its page, for whoever may read that page.
//! It goes through the page's own query, so a draft or a section kept from
//! a reader is no more in the file than on the page. Anything else leads
//! back to the page, which says what there is.

use std::sync::LazyLock;

use axum::Router;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use blog_application::queries::GetArticle;
use blog_application::{ArticleDto, ArticleLookup};
use moka::sync::Cache;
use serde::Serialize;
use sk_document::{Block, ContentKind, ImageName};
use sk_kernel::{Actor, QueryHandler};
use sk_media::ReadImage;
use tokio::sync::Semaphore;

use super::download::{PDF, attachment, file_name, reader};
use super::formula::{self, Node};
use crate::app::routes::Detail;
use crate::features::blog::Form;
use crate::features::document::technology_named;
use crate::i18n::{I18nLocaleTrait, Locale, td_string};
use crate::server::{AppState, figures, owner};
use crate::shared::i18n::Date;

const TEMPLATE: &str = concat!(
    include_str!("../../../pdf/base.typ"),
    include_str!("../../../pdf/formula.typ"),
    include_str!("../../../pdf/article.typ"),
);

/// How many files are made at once: laying pages out keeps a processor busy,
/// and anyone may ask for one.
static AT_ONCE: Semaphore = Semaphore::const_new(2);

/// What the kept files may weigh together.
const KEPT_BYTES: u64 = 32 * 1024 * 1024;

/// The last files made, by the data they were made from: what a reader may
/// see is already in it, so two readers share a file only when they may read
/// the same thing.
static FILES: LazyLock<Cache<Vec<u8>, Bytes>> = LazyLock::new(|| {
    Cache::builder()
        .max_capacity(KEPT_BYTES)
        .weigher(|data: &Vec<u8>, pdf: &Bytes| {
            u32::try_from(data.len() + pdf.len()).unwrap_or(u32::MAX)
        })
        .build()
});

/// What the template reads as `data.json`.
#[derive(Debug, Serialize)]
struct Sheet {
    lang: &'static str,
    /// « Article » or « Workshop ».
    kind: &'static str,
    title: String,
    summary: Option<String>,
    name: String,
    dates: Vec<String>,
    origin: String,
    /// The page the file comes from.
    address: String,
    address_label: String,
    words: Words,
    parts: Vec<Part>,
}

/// The words the blocks are labelled with.
#[derive(Debug, Serialize)]
struct Words {
    tones: Tones,
    decision: &'static str,
    reason: &'static str,
    alternatives: &'static str,
    before: &'static str,
    after: &'static str,
    technology: &'static str,
}

#[derive(Debug, Serialize)]
struct Tones {
    note: &'static str,
    warning: &'static str,
    exercise: &'static str,
}

impl Words {
    fn of(locale: Locale) -> Self {
        Self {
            tones: Tones {
                note: td_string!(locale, document.tones.note),
                warning: td_string!(locale, document.tones.warning),
                exercise: td_string!(locale, document.tones.exercise),
            },
            decision: td_string!(locale, document.decision),
            reason: td_string!(locale, document.reason),
            alternatives: td_string!(locale, document.alternatives),
            before: td_string!(locale, document.before),
            after: td_string!(locale, document.after),
            technology: td_string!(locale, document.technology),
        }
    }
}

/// A block, as the document writes it unless the server has to draw it.
#[derive(Debug, Serialize)]
#[serde(untagged)]
enum Part {
    Written(Block),
    Made(Made),
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Made {
    Image {
        /// The file's name beside the data.
        image: String,
        alt: String,
        caption: Option<String>,
    },
    Drawing {
        svg: String,
        alt: String,
        caption: Option<String>,
    },
    Formula {
        tree: Node,
        /// The source, for who cannot see the formula.
        alt: String,
        caption: Option<String>,
    },
    Technology {
        name: String,
        link: Option<String>,
        note: Option<String>,
    },
    /// What could not be drawn, by its description: the reader knows that
    /// something is missing.
    Missing { alt: String },
}

/// An image of the document, as the template opens it.
type Image = (String, Vec<u8>);

/// The files of every article and workshop, each beside its page.
pub(crate) fn routes<S: Clone + Send + Sync + 'static>(state: &AppState) -> Router<S> {
    let mut router = Router::new();

    for form in [Form::Article, Form::Workshop] {
        for locale in Locale::get_all().iter().copied() {
            let state = state.clone();
            router = router.route(
                &form.pdf(locale, "{slug}"),
                get(move |slug, headers| download(state.clone(), locale, form, slug, headers)),
            );
        }
    }

    router
}

async fn download(
    state: AppState,
    locale: Locale,
    form: Form,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let page = || Redirect::to(&form.detail().path(locale, &slug)).into_response();

    let Ok(parsed) = slug.parse() else {
        return page();
    };

    let Some(actor) = reader(&state, &headers).await else {
        return page();
    };

    let lookup = state
        .blog
        .handle(GetArticle {
            actor: actor.clone(),
            language: locale.into(),
            form: form.into(),
            slug: parsed,
        })
        .await;

    let article = match lookup {
        Ok(ArticleLookup::Found(article)) => *article,
        Ok(_) => return page(),
        Err(error) => {
            tracing::error!(%error, "cannot read an article to make its PDF");
            return page();
        }
    };

    let name = match owner::identity(&state).await {
        Ok(Some(owner)) => owner.full_name(),
        Ok(None) => return page(),
        Err(error) => {
            tracing::error!(%error, "cannot read the owner's identity");
            return page();
        }
    };

    let file = file_name(&name, &article.title, locale.into());
    let (sheet, images) = sheet(&state, &actor, article, locale, form, name).await;

    match typeset(&sheet, images).await {
        Ok(pdf) => {
            tracing::info!(lang = locale.code(), "article downloaded");
            let mut response = attachment(&file, PDF, pdf);
            // The page is what search engines should show.
            response.headers_mut().insert(
                HeaderName::from_static("x-robots-tag"),
                HeaderValue::from_static("noindex"),
            );
            response
        }
        Err(error) => {
            tracing::error!(error, "cannot make an article's PDF");
            page()
        }
    }
}

async fn sheet(
    state: &AppState,
    actor: &Actor,
    article: ArticleDto,
    locale: Locale,
    form: Form,
    name: String,
) -> (Sheet, Vec<Image>) {
    let origin = state.site().origin().to_owned();
    let address = format!(
        "{origin}{}",
        form.detail().path(locale, article.slug.as_str())
    );
    let written = |day| Date::from(day).written(locale);
    let mut parts = Vec::new();
    let mut images = Vec::new();

    for block in article.body.blocks() {
        parts.push(match block {
            Block::Image {
                image,
                alt,
                caption,
                ..
            } => Part::Made(match stored(state, form.content(), image).await {
                Some(bytes) => {
                    images.push((image.as_str().to_owned(), bytes));
                    Made::Image {
                        image: image.as_str().to_owned(),
                        alt: alt.clone(),
                        caption: caption.clone(),
                    }
                }
                None => Made::Missing { alt: alt.clone() },
            }),
            Block::Technology { technology, note } => {
                let (name, projects) = technology_named(state, actor, locale, technology)
                    .await
                    .unwrap_or_else(|| (technology.clone(), 0));
                Part::Made(Made::Technology {
                    name,
                    link: (projects > 0).then(|| {
                        format!("{origin}{}", Detail::Technology.path(locale, technology))
                    }),
                    note: note.clone(),
                })
            }
            block => part(block),
        });
    }

    let sheet =
        Sheet {
            lang: locale.code(),
            kind: form.one(locale),
            title: article.title,
            summary: Some(article.summary).filter(|summary| !summary.is_empty()),
            name,
            dates: article
                .published
                .map(|day| td_string!(locale, blog.published_on, date = written(day)).to_string())
                .into_iter()
                .chain(article.revised.map(|day| {
                    td_string!(locale, blog.revised_on, date = written(day)).to_string()
                }))
                .collect(),
            address_label: address
                .split_once("://")
                .map_or(address.as_str(), |(_, rest)| rest)
                .to_owned(),
            origin,
            address,
            words: Words::of(locale),
            parts,
        };
    (sheet, images)
}

/// A block that needs nothing from elsewhere: as written, or drawn from its
/// source.
fn part(block: &Block) -> Part {
    let missing = |why: String, alt: &str| {
        tracing::error!(why, "a published figure cannot be drawn");
        Made::Missing {
            alt: alt.to_owned(),
        }
    };

    match block {
        Block::Formula { source, caption } => Part::Made(formula::read(source).map_or_else(
            |why| missing(why, source),
            |tree| Made::Formula {
                tree,
                alt: source.clone(),
                caption: caption.clone(),
            },
        )),
        Block::Drawing {
            source,
            alt,
            caption,
        } => Part::Made(figures::drawing(source).map_or_else(
            |why| missing(why, alt),
            |svg| Made::Drawing {
                svg: svg.to_string(),
                alt: alt.clone(),
                caption: caption.clone(),
            },
        )),
        // The drawings of an imported case study: an article has none.
        Block::Figure { alt, .. } => Part::Made(Made::Missing { alt: alt.clone() }),
        block => Part::Written(block.clone()),
    }
}

async fn stored(state: &AppState, kind: ContentKind, name: &ImageName) -> Option<Vec<u8>> {
    let image = state
        .media
        .as_deref()?
        .read
        .handle(ReadImage {
            kind,
            name: name.clone(),
        })
        .await;

    match image {
        Ok(image) => image.map(|image| image.bytes),
        Err(error) => {
            tracing::error!(%error, "cannot read an image of an article");
            None
        }
    }
}

/// The file of `sheet`, made once for the readers who ask for the same.
async fn typeset(sheet: &Sheet, images: Vec<Image>) -> Result<Bytes, String> {
    let data = serde_json::to_vec(sheet).map_err(|error| error.to_string())?;

    if let Some(pdf) = FILES.get(&data) {
        return Ok(pdf);
    }

    let _turn = AT_ONCE.acquire().await.map_err(|error| error.to_string())?;
    // Laying out pages is work for a thread of its own, not the runtime's.
    tokio::task::spawn_blocking(move || {
        FILES
            .try_get_with(data.clone(), || {
                sk_pdf::typeset(sk_pdf::Document {
                    template: TEMPLATE,
                    data: &data,
                    images: &images,
                    fonts: &figures::FONTS_WITH_MATH,
                })
                .map(Bytes::from)
                .map_err(|error| error.to_string())
            })
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use sk_document::{Inline, Step, Tone};

    use super::*;

    fn sheet(blocks: &[Block]) -> Sheet {
        Sheet {
            lang: "fr",
            kind: "Article",
            title: "Un « titre » #sans balisage".to_owned(),
            summary: Some("Un résumé.".to_owned()),
            name: "Childéric SOCGNA".to_owned(),
            dates: vec!["Publié le 26 décembre 2026".to_owned()],
            origin: "https://example.com".to_owned(),
            address: "https://example.com/fr/articles/un-titre".to_owned(),
            address_label: "example.com/fr/articles/un-titre".to_owned(),
            words: Words::of(Locale::fr),
            parts: blocks.iter().map(part).collect(),
        }
    }

    fn text(text: &str) -> Vec<Inline> {
        vec![Inline::Text {
            text: text.to_owned(),
        }]
    }

    fn formula(source: &str) -> Block {
        Block::Formula {
            source: source.to_owned(),
            caption: None,
        }
    }

    #[tokio::test]
    async fn every_block_comes_out_in_the_pdf() {
        let sheet = sheet(&[
            Block::Heading {
                level: 2,
                text: "Une section".to_owned(),
                visibility: sk_kernel::Visibility::Public,
            },
            Block::Paragraph {
                children: vec![
                    Inline::Emphasis {
                        children: text("penché, sur plusieurs mots"),
                    },
                    Inline::Code {
                        text: "let x = 1;".to_owned(),
                    },
                    Inline::Link {
                        href: "/fr/projects".to_owned(),
                        children: text("les projets"),
                    },
                ],
            },
            Block::List {
                ordered: true,
                items: vec![text("un"), text("deux")],
            },
            Block::Code {
                language: Some("rust".to_owned()),
                source: "fn main() {}".to_owned(),
            },
            Block::Code {
                language: Some("nothing-known".to_owned()),
                source: "a → b".to_owned(),
            },
            Block::Quote {
                children: text("Une citation"),
            },
            Block::Callout {
                tone: Tone::Warning,
                paragraphs: vec![text("Attention")],
            },
            Block::Drawing {
                source: "#rect(width: 20pt, height: 10pt)".to_owned(),
                alt: "Un rectangle".to_owned(),
                caption: Some("Figure".to_owned()),
            },
            Block::KeyFigure {
                value: "-40 %".to_owned(),
                label: "de temps".to_owned(),
            },
            Block::Decision {
                choice: "Rust".to_owned(),
                reason: "La sûreté".to_owned(),
                alternatives: Some("Go".to_owned()),
            },
            Block::BeforeAfter {
                before: "2 min".to_owned(),
                after: "2 s".to_owned(),
            },
            Block::Timeline {
                steps: vec![Step {
                    when: "2024".to_owned(),
                    what: "Le début".to_owned(),
                }],
            },
        ]);
        let pdf = typeset(&sheet, Vec::new()).await.expect("typeset");

        assert!(pdf.starts_with(b"%PDF-"));
        assert!(String::from_utf8_lossy(&pdf).contains("https://example.com/fr/projects"));
    }

    #[tokio::test]
    async fn the_formulas_a_page_draws_are_composed_in_the_pdf() {
        for source in [
            r"\frac{a}{b} \leq \sqrt[3]{x} + \sqrt{y}",
            r"\sum_{i=1}^{n} i = \frac{n(n+1)}{2}, \quad \int_0^1 f(x)\,dx",
            r"\left( \frac{1}{2} \right] \big( \binom{n}{k} \big)",
            r"\begin{aligned} a &= b + c \\ &= d & e &= f \end{aligned}",
            r"\begin{align} a &= b \\ c &= d \end{align}",
            r"f(x) = \begin{cases} 0 & \text{si } x < 0 \\ 1 & \text{sinon} \end{cases}",
            r"\begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}",
            r"\begin{array}{|l|c|r|} \hline a & b & c \\ \hline d & e & f \\ \hline \end{array}",
            r"\hat{x} \vec{AB} \overline{ab} \underline{c} \mathring{A} \widetilde{xyz}",
            r"\overbrace{a+b}^{n} \underbrace{c+d}_{m} \overset{!}{=} \underset{x}{\lim}",
            r"\mathbf{A}\,\mathbb{R}\,\mathcal{L}\,\mathfrak{g}\,\mathrm{d}x\,\boldsymbol{\alpha}",
            r"\color{red} x + y \not= z \neq w \notin A",
            r"A \xrightarrow{f} B \xleftarrow[g]{h} C \quad x := y \implies f'(x)",
            r"\lim_{x \to \infty} \sin x \operatorname{arg\,max}_\theta \ell(\theta)",
            r"\text{<script>#panic()</script>} \{ a \mid b \} \| v \| \ldots \cdots",
            r"\displaystyle \prod_{k} {\scriptstyle a} \textstyle b",
        ] {
            let Part::Made(made @ Made::Formula { .. }) = part(&formula(source)) else {
                panic!("{source} is not read");
            };

            let mut sheet = sheet(&[]);
            sheet.parts = vec![Part::Made(made)];
            let made = typeset(&sheet, Vec::new()).await;
            assert!(made.is_ok(), "{source}: {made:?}");
        }
    }
}
