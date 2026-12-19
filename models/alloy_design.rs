use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlloyIngredient {
    pub symbol: String,
    pub weight_pct: f64,
}

impl AlloyIngredient {
    pub fn new(symbol: &str, weight_pct: f64) -> Self {
        Self {
            symbol: symbol.to_ascii_uppercase(),
            weight_pct,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlloyComposition {
    pub name: String,
    pub ingredients: Vec<AlloyIngredient>,
    pub notes: String,
    pub created_at: Option<String>,
}

impl Default for AlloyComposition {
    fn default() -> Self {
        Self {
            name: "New Alloy".to_string(),
            ingredients: Vec::new(),
            notes: String::new(),
            created_at: None,
        }
    }
}

impl AlloyComposition {
    pub fn total_wt(&self) -> f64 {
        self.ingredients.iter().map(|i| i.weight_pct).sum::<f64>()
    }

    pub fn find(&self, symbol: &str) -> Option<f64> {
        self.ingredients
            .iter()
            .find(|i| i.symbol.eq_ignore_ascii_case(symbol))
            .map(|i| i.weight_pct)
    }

    pub fn has_element(&self, symbol: &str) -> bool {
        self.ingredients.iter().any(|i| i.symbol.eq_ignore_ascii_case(symbol))
    }

    pub fn set_element(&mut self, symbol: &str, weight_pct: f64) {
        let upper = symbol.to_ascii_uppercase();
        if let Some(ing) = self.ingredients.iter_mut().find(|i| i.symbol == upper) {
            ing.weight_pct = weight_pct;
        } else if weight_pct > 0.0 {
            self.ingredients.push(AlloyIngredient::new(symbol, weight_pct));
        }
    }

    pub fn remove_element(&mut self, symbol: &str) {
        let upper = symbol.to_ascii_uppercase();
        self.ingredients.retain(|i| i.symbol != upper);
    }

    pub fn to_summary(&self) -> String {
        if self.ingredients.is_empty() {
            return "No elements defined.".to_string();
        }
        let mut lines: Vec<String> = self
            .ingredients
            .iter()
            .map(|i| format!("  {}: {:.2} wt%", i.symbol, i.weight_pct))
            .collect();
        lines.sort();
        lines.push(format!("  Total: {:.2} wt%", self.total_wt()));
        lines.join("\n")
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<AlloyComposition, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlloyPredictionResult {
    pub composition: AlloyComposition,
    pub prediction_text: String,
    pub predicted_at: Option<String>,
}

pub fn default_presets() -> Vec<AlloyComposition> {
    vec![
        AlloyComposition {
            name: "304 Stainless Steel".to_string(),
            ingredients: vec![
                AlloyIngredient::new("Fe", 69.0),
                AlloyIngredient::new("Cr", 18.0),
                AlloyIngredient::new("Ni", 9.0),
                AlloyIngredient::new("Mn", 2.0),
                AlloyIngredient::new("Si", 1.0),
                AlloyIngredient::new("C", 0.05),
            ],
            notes: "Austenitic stainless steel, excellent corrosion resistance.".to_string(),
            created_at: None,
        },
        AlloyComposition {
            name: "4140 Alloy Steel".to_string(),
            ingredients: vec![
                AlloyIngredient::new("Fe", 97.0),
                AlloyIngredient::new("Cr", 1.0),
                AlloyIngredient::new("Mo", 0.2),
                AlloyIngredient::new("Mn", 0.8),
                AlloyIngredient::new("Si", 0.3),
                AlloyIngredient::new("C", 0.4),
            ],
            notes: "Low-alloy chromium-molybdenum steel." .to_string(),
            created_at: None,
        },
        AlloyComposition {
            name: "6061 Aluminium".to_string(),
            ingredients: vec![
                AlloyIngredient::new("Al", 96.0),
                AlloyIngredient::new("Mg", 1.0),
                AlloyIngredient::new("Si", 0.6),
                AlloyIngredient::new("Cu", 0.2),
                AlloyIngredient::new("Cr", 0.2),
            ],
            notes: "Heat-treatable aluminium alloy." .to_string(),
            created_at: None,
        },
        AlloyComposition {
            name: "Ti-6Al-4V".to_string(),
            ingredients: vec![
                AlloyIngredient::new("Ti", 90.0),
                AlloyIngredient::new("Al", 6.0),
                AlloyIngredient::new("V", 4.0),
            ],
            notes: "Alpha-beta titanium alloy, aerospace grade." .to_string(),
            created_at: None,
        },
        AlloyComposition {
            name: "Tool Steel (H13-like)".to_string(),
            ingredients: vec![
                AlloyIngredient::new("Fe", 95.5),
                AlloyIngredient::new("Cr", 4.75),
                AlloyIngredient::new("Mo", 1.3),
                AlloyIngredient::new("V", 1.0),
                AlloyIngredient::new("Si", 1.0),
                AlloyIngredient::new("C", 0.4),
            ],
            notes: "Hot-work tool steel." .to_string(),
            created_at: None,
        },
    ]
}
