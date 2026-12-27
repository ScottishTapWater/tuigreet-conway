#[tokio::test]
async fn life_stays_outside_the_prompt() {
  use crate::ui::bg_animation::{self, Kind};
  let greeter = test_greeter();
  {
    let mut g = greeter.write().await;
    g.animation = Some(bg_animation::build_default(Kind::Life));
    g.mode = Mode::Username;
  }
  let buf = render_ui(greeter, 100, 30).await;
  for x in 28..72 {
    assert!(!matches!(buf[(x, 15)].symbol(), "▀" | "·"));
  }
}
