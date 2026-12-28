use super::*;

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs MYSTIFY_FIXTURE and a GPU"]
async fn terminal_look_pictures() {
    let mut w = Walk::playing((1360, 716)).await;
    add_fonts(&mut w.host.ctx);
    w.app.0.set_skin(&mut w.host.ctx, Skin::Terminal);
    w.desk().extra.compact = true;
    w.desk().v.pane = Pane::Details;
    w.go(Route::home()).await;
    w.save("t-home");
    let field = w.desk().v.search_rect;
    w.press(field.center());
    w.wait().await;
    w.save("t-search");
    w.host.ctx.set_focus(None);
    w.go(list("m_road")).await;
    w.save("t-playlist");
    w.desk().v.pane = Pane::Queue;
    w.wait().await;
    w.save("t-queue");
    w.desk().v.pane = Pane::Lyrics;
    w.wait().await;
    w.save("t-lyrics");
    w.desk().v.pane = Pane::None;
    w.go(Route::Settings).await;
    w.save("t-settings");
}
