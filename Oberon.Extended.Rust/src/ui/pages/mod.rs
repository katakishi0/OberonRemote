//! Pages.

pub mod about;
pub mod controllers;
pub mod experimental;
pub mod help;
pub mod home;
pub mod logs;
pub mod settings;

use egui::Ui;

use crate::app::{App, Page};

pub fn show(app: &mut App, ui: &mut Ui, page: Page) {
    match page {
        Page::Home => home::show(app, ui),
        Page::Network => settings::show_network(app, ui),
        Page::Controllers => controllers::show(app, ui),
        Page::Experimental => experimental::show(app, ui),
        Page::Settings => settings::show(app, ui),
        Page::Logs => logs::show(app, ui),
        Page::Help => help::show(app, ui),
        Page::About => about::show(app, ui),
    }
}

/// Draws a smooth sparkline with a soft fill under the line.
pub fn sparkline(
    painter: &egui::Painter,
    rect: egui::Rect,
    data: &std::collections::VecDeque<f32>,
    max: f32,
    color: egui::Color32,
) {
    if data.len() < 2 {
        return;
    }
    let n = data.len();
    let step = rect.width() / (n as f32 - 1.0);
    let points: Vec<egui::Pos2> = data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            egui::pos2(
                rect.left() + step * i as f32,
                rect.bottom() - (v / max.max(1.0)).clamp(0.0, 1.0) * (rect.height() - 4.0),
            )
        })
        .collect();
    let mut fill = points.clone();
    fill.push(rect.right_bottom());
    fill.push(rect.left_bottom());
    painter.add(egui::Shape::convex_polygon(
        fill,
        egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28),
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::line(
        points.clone(),
        egui::Stroke::new(2.0, color),
    ));
    if let Some(last) = points.last() {
        painter.circle_filled(*last, 4.0, color);
        painter.circle_filled(
            *last,
            8.0,
            egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 60),
        );
    }
}
