//! The drawing's step before the page is hydrated.

/// Sets the drawing to the chapter being read as soon as the page is read,
/// and keeps it there while the visitor scrolls, until the page is hydrated
/// and `follow_scroll` marks the stage `data-live`. Without it, a page opened
/// scrolled (a reload, the back button) shows a chapter over the drawing of
/// the greeting until the application loads.
///
/// Keep in step with `track::progress`, `track::shows_schema` and the focus
/// line of `follow_scroll` (`NARROW`, `NARROW_STAGE`).
pub(crate) const EARLY_STEP: &str = r#"(()=>{const journey=document.currentScript.closest(".journey"),stage=journey?.querySelector(".stage"),chapters=[...(journey?.querySelectorAll(".chapters > .chapter")||[])];if(!stage||!chapters.length)return;const follow=()=>{if(stage.hasAttribute("data-live")){removeEventListener("scroll",follow);removeEventListener("resize",follow);return}const h=innerHeight,top=matchMedia("(max-width: 920px)").matches?(document.querySelector(".nav")?.getBoundingClientRect().height||0)+h*.46:0,focus=top+(h-top)/2;let p=0;chapters.forEach((chapter,i)=>{const r=chapter.getBoundingClientRect();if(r.top<=focus)p=i+(r.height>0?Math.min((focus-r.top)/r.height,1):1)-.5});p=Math.min(Math.max(p,0),chapters.length-1);stage.dataset.step=Math.round(p);stage.classList.toggle("schema",p>2.5&&p<3.5)};follow();addEventListener("scroll",follow,{passive:true});addEventListener("resize",follow)})()"#;
