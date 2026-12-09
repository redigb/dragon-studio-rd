//! Escenarios y conjuntos registrados (contrato §2).
//!
//! **Añadir un escenario** (historia 5): escribir una función `fn(&mut ScenarioBuilder)` en el
//! módulo de su feature y registrarla aquí con una línea. Ejemplo:
//!
//! ```ignore
//! pub fn plegar_name(s: &mut ScenarioBuilder) {
//!     s.click_hierarchy_row("Planeta");
//!     s.toggle_card("Name");
//!     s.check("P.1", "La tarjeta Name se pliega", card_collapsed("Name", true));
//!     s.toggle_card("Name");
//!     s.check("P.2", "Y se vuelve a desplegar", card_collapsed("Name", false));
//! }
//! // en registry(): .scenario("00x_plegar_name", "Plegar Name", s00x::plegar_name)
//! ```
//!
//! Los ids de escenario solo usan `[a-z0-9_]`; los ids de paso (`H1.2`) son únicos dentro de su
//! escenario y siguen la numeración del `quickstart.md` de la feature que validan.

pub mod metrics;
pub mod s001;
pub mod s002;

use crate::builder::ScenarioBuilder;
use crate::checks::selected;

pub type BuildFn = fn(&mut ScenarioBuilder);

pub struct ScenarioDef {
    pub id: &'static str,
    pub title: &'static str,
    pub build: BuildFn,
}

pub struct SuiteDef {
    pub name: &'static str,
    pub description: &'static str,
    pub scenarios: Vec<&'static str>,
}

/// Lo que puede pedirse en el comando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Suite(String),
    Scenario(String),
}

#[derive(Default)]
pub struct Registry {
    pub scenarios: Vec<ScenarioDef>,
    pub suites: Vec<SuiteDef>,
}

/// Conjunto implícito con todos los escenarios.
pub const ALL: &str = "todo";

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl Registry {
    pub fn scenario(mut self, id: &'static str, title: &'static str, build: BuildFn) -> Self {
        assert!(valid_name(id), "id de escenario inválido: {id}");
        assert!(self.find(id).is_none(), "escenario repetido: {id}");
        self.scenarios.push(ScenarioDef { id, title, build });
        self
    }

    pub fn suite(
        mut self,
        name: &'static str,
        description: &'static str,
        ids: &[&'static str],
    ) -> Self {
        assert!(
            valid_name(name) && name != ALL,
            "nombre de conjunto inválido: {name}"
        );
        for id in ids {
            assert!(
                self.find(id).is_some(),
                "el conjunto {name} usa un escenario desconocido: {id}"
            );
        }
        self.suites.push(SuiteDef {
            name,
            description,
            scenarios: ids.to_vec(),
        });
        self
    }

    pub fn find(&self, id: &str) -> Option<&ScenarioDef> {
        self.scenarios.iter().find(|scenario| scenario.id == id)
    }

    pub fn select(&self, name: &str) -> Option<Selection> {
        if name == ALL || self.suites.iter().any(|suite| suite.name == name) {
            Some(Selection::Suite(name.into()))
        } else if self.find(name).is_some() {
            Some(Selection::Scenario(name.into()))
        } else {
            None
        }
    }

    /// Escenarios de una selección, en orden y sin repetir.
    pub fn expand(&self, selection: &Selection) -> Vec<&ScenarioDef> {
        match selection {
            Selection::Scenario(id) => self.find(id).into_iter().collect(),
            Selection::Suite(name) if name == ALL => self.scenarios.iter().collect(),
            Selection::Suite(name) => self
                .suites
                .iter()
                .filter(|suite| suite.name == name)
                .flat_map(|suite| suite.scenarios.iter())
                .filter_map(|id| self.find(id))
                .collect(),
        }
    }

    pub fn listing(&self) -> String {
        let mut out = String::from("Conjuntos:\n");
        out.push_str(&format!("  {ALL:<22} todos los escenarios\n"));
        for suite in &self.suites {
            out.push_str(&format!("  {:<22} {}\n", suite.name, suite.description));
        }
        out.push_str("\nEscenarios:\n");
        for scenario in &self.scenarios {
            out.push_str(&format!("  {:<22} {}\n", scenario.id, scenario.title));
        }
        out
    }
}

/// Escenario de humo: el arnés sabe arrancar el editor y cerrarlo.
fn arranque(s: &mut ScenarioBuilder) {
    s.wait_frames(10);
}

/// Escenario de humo: un clic simulado llega a la Jerarquía.
fn seleccion(s: &mut ScenarioBuilder) {
    s.click_hierarchy_row("Cubo");
    s.check(
        "S.1",
        "Clic en la fila Cubo de la Jerarquía lo selecciona",
        selected("Cubo"),
    );
}

pub fn registry() -> Registry {
    Registry::default()
        .scenario("000_arranque", "Humo: abrir y cerrar el editor", arranque)
        .scenario(
            "000_seleccion",
            "Humo: seleccionar con un clic simulado",
            seleccion,
        )
        .scenario(
            "001_h4_camara",
            "001 · Historia 4: cámara del editor",
            s001::h4_camera,
        )
        .scenario(
            "001_h3_rotacion_viva",
            "001 · Historia 3: la rotación del Planeta cambia en vivo",
            s001::h3_live_rotation,
        )
        .scenario(
            "002_h1_transform",
            "002 · Historia 1: editar el Transform",
            s002::h1_transform,
        )
        .scenario(
            "002_h2_deshacer",
            "002 · Historia 2: deshacer y rehacer",
            s002::h2_undo,
        )
        .scenario(
            "002_h3_componentes",
            "002 · Historia 3: ver todos los componentes",
            s002::h3_components,
        )
        .scenario(
            "002_h3_inspector_scroll",
            "002 · Historia 3, paso 5: desplazar el Inspector con la rueda",
            s002::h3_inspector_scroll,
        )
        .scenario(
            "metricas",
            "Métricas: FPS con la escena de demostración",
            metrics::metrics,
        )
        .suite(
            "validar_001",
            "Validación pendiente de la feature 001 (rotación en vivo y cámara)",
            &["001_h3_rotacion_viva", "001_h4_camara"],
        )
        .suite(
            "humo",
            "Comprobaciones mínimas del propio arnés",
            &["000_arranque", "000_seleccion"],
        )
        .suite(
            "validar_002",
            "Validación de la feature 002 (historias 1–3)",
            &[
                "002_h1_transform",
                "002_h2_deshacer",
                "002_h3_componentes",
                "002_h3_inspector_scroll",
            ],
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty(_: &mut ScenarioBuilder) {}

    fn sample() -> Registry {
        Registry::default()
            .scenario("a", "A", empty)
            .scenario("b", "B", empty)
            .suite("s", "S", &["b", "a"])
    }

    #[test]
    fn select_suites_scenarios_and_all() {
        let registry = sample();
        assert_eq!(registry.select("s"), Some(Selection::Suite("s".into())));
        assert_eq!(registry.select("a"), Some(Selection::Scenario("a".into())));
        assert_eq!(registry.select(ALL), Some(Selection::Suite(ALL.into())));
        assert_eq!(registry.select("nada"), None);
    }

    #[test]
    fn expand_keeps_suite_order() {
        let registry = sample();
        let ids: Vec<&str> = registry
            .expand(&Selection::Suite("s".into()))
            .iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(ids, vec!["b", "a"]);
        assert_eq!(registry.expand(&Selection::Suite(ALL.into())).len(), 2);
    }

    #[test]
    #[should_panic(expected = "escenario repetido")]
    fn duplicated_ids_are_rejected() {
        let _ = Registry::default()
            .scenario("a", "A", empty)
            .scenario("a", "A", empty);
    }

    #[test]
    fn real_registry_builds_and_has_unique_step_ids() {
        let registry = registry();
        for scenario in &registry.scenarios {
            let mut builder = ScenarioBuilder::new();
            (scenario.build)(&mut builder);
            let mut ids: Vec<String> = builder
                .into_steps()
                .into_iter()
                .filter_map(|step| step.label.map(|label| label.id))
                .collect();
            let total = ids.len();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), total, "ids de paso repetidos en {}", scenario.id);
        }
    }
}
