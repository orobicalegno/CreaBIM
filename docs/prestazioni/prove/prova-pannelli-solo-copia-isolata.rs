
#[cfg(test)]
mod prova_pannelli_solo_copia_isolata {
    //! Isolated check (copy only, never in the program): what the web
    //! panes' states cost per frame.
    use super::*;
    use std::time::Instant;

    fn ms(n: usize, mut f: impl FnMut()) -> f64 {
        let a = Instant::now();
        for _ in 0..n {
            f();
        }
        a.elapsed().as_secs_f64() * 1000.0 / n as f64
    }

    #[test]
    #[ignore = "isolated check"]
    fn prova_costo_dei_pannelli() {
        creabim_core::model::set_verify_index(false);
        let ctx = egui::Context::default();
        for (name, lines) in [("casa", 0usize), ("casa + 640 linee", 640), ("casa + 10.000 linee", 10000)] {
            let mut app = crate::app::test_app();
            app.load_model(creabim_core::starter::starter_house());
            let view = app
                .doc
                .model()
                .iter()
                .find(|e| e.name == "Ground Floor plan")
                .unwrap()
                .id;
            app.active_view = Some(view);
            let mut tx = creabim_core::Transaction::new("lines");
            let mut ids = vec![];
            for i in 0..lines {
                let x = (i % 100) as f64 * 0.15;
                let y = (i / 100) as f64 * 0.15 - 3.0;
                let e = creabim_core::Element::new(
                    "line",
                    ElementKind::Detail(creabim_core::DetailItem::new(
                        view,
                        creabim_core::DetailKind::draft(creabim_core::DraftShape::Line),
                        vec![glam::DVec2::new(x, y), glam::DVec2::new(x + 0.1, y + 0.05)],
                    )),
                );
                ids.push(e.id);
                tx = tx.insert(e);
            }
            if lines > 0 {
                app.doc.commit(tx).unwrap();
            }
            app.selection.extend(ids.iter().copied(), false);
            let now = ms(5, || {
                std::hint::black_box(app.left_state_now());
            });
            let state = app.left_state_now();
            let text = state.to_string();
            let ser = ms(5, || {
                std::hint::black_box(state.to_string());
            });
            let cmp = ms(20, || {
                std::hint::black_box(text == state.to_string());
            });
            let key = ms(5, || {
                std::hint::black_box(format!("{:?}", app.selection));
            });
            let cached = ms(20, || {
                std::hint::black_box(app.left_state());
            });
            let top = ms(5, || {
                std::hint::black_box(app.top_state(&ctx));
            });
            let status = ms(5, || {
                std::hint::black_box(app.status_state().to_string());
            });
            let nav = ms(5, || {
                std::hint::black_box(app.nav_state().to_string());
            });
            println!(
                "PANNELLI {name}: {} elementi, {} selezionati | colonna sinistra da rifare {now:.2} ms, dalla cache {cached:.2} ms (chiave: selezione scritta in testo {key:.2} ms) | testo JSON {} kB, scriverlo {ser:.2} ms, scriverlo e confrontarlo {cmp:.2} ms | barra in alto {top:.2} ms | barra di stato (con testo) {status:.2} ms | navigazione {nav:.2} ms",
                app.doc.model().len(),
                app.selection.len(),
                text.len() / 1024,
            );
        }
    }
}
