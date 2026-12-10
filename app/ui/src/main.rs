//! L'interface de pupitre : l'établi, son bandeau, sa table de la tonalité, sa palette et l'export
//! du cahier des tables, sa boîte d'idées, l'import d'un dossier, la vue d'une idée importée et sa
//! lecture simple, et le pont des commandes de l'établi.

mod app;
mod bandeau;
mod boite;
mod ecoute;
mod entete;
mod export;
mod import;
mod natif;
mod panneau_palette;
mod recherche;
mod vue_table;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
