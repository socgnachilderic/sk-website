//! Where the home page's bar rests before the page is hydrated.

/// Docks the cartouche at the top as soon as the page is read when it opens
/// scrolled past the first screen (a reload, the back button), and follows
/// the scroll until the page is hydrated and `BarState` marks the bar
/// `data-live`. Without it, the bar stays at the foot of the screen, over
/// the chapters, until the application loads.
///
/// Keep in step with `BarState::update` (`DOCK_AFTER`, `NARROW`).
pub(crate) const EARLY_DOCK: &str = r#"(()=>{const nav=document.currentScript.previousElementSibling,line=document.querySelector(".topline");if(!nav)return;const follow=()=>{if(nav.hasAttribute("data-live")){removeEventListener("scroll",follow);removeEventListener("resize",follow);return}if(matchMedia("(max-width: 920px)").matches)return;const top=scrollY>=innerHeight*.4;nav.classList.toggle("sheet-foot",!top);nav.classList.toggle("scrolled",top);line?.classList.toggle("gone",top)};follow();addEventListener("scroll",follow,{passive:true});addEventListener("resize",follow)})()"#;
