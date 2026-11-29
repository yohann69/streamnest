use crate::app::State;
use crate::icons::Icon;
use crate::theme::*;
use crate::widgets::{self, Lead};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let c = &mut st.cfg;
    let mut t = [c.movies, c.tv, c.music];
    widgets::grid(ui, 3, 180.0, 160.0, |ui, i, size| {
        let (col, icon, title, sub) = match i {
            0 => (rgb(0xF59E0B), Icon::Film, "Movies", "New releases and classics."),
            1 => (rgb(0x22B8F0), Icon::Tv, "TV Shows", "Every episode, the day it airs."),
            _ => (GREEN, Icon::Music, "Music", "Albums from artists you follow."),
        };
        if widgets::tile(ui, t[i], Lead::Icon(icon, col), title, sub, None, size).clicked() {
            t[i] = !t[i];
        }
    });
    c.movies = t[0];
    c.tv = t[1];
    c.music = t[2];
}
