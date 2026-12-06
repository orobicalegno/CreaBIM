fn verifica_c2_mouse_fermo() {
    for snaps in [false, true] {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let ids = add_lines(&mut b.app, 160);
        b.app.plan.snap.on = snaps;
        b.select(&ids);
        let ctx = b.ctx.clone();
        b.app.run_command(&ctx, crate::commands::Command::Move, None);
        let base = egui::Pos2::new(600.0, 500.0);
        b.click(base);
        b.hover(egui::Pos2::new(640.0, 520.0));
        b.hover(egui::Pos2::new(650.0, 525.0));
        let mut changed = 0;
        let mut repaint = 0;
        for _ in 0..60 {
            let r0 = b.app.doc.model().revision();
            b.frame(vec![]);
            if b.app.doc.model().revision() != r0 {
                changed += 1;
            }
            if b.ctx.has_requested_repaint() {
                repaint += 1;
            }
        }
        println!("snap {snaps}: 60 fotogrammi senza input: modello cambiato {changed} volte, nuovo fotogramma chiesto {repaint} volte");
    }
}
