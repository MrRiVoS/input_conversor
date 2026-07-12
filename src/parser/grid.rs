#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridBlk {
    Cart,
    Di,
    Dj,
    Dk,
    Por,
    Permi,
    Permj,
    Permk,
    Cpor,
    Prpor,
}

#[derive(Debug)]
pub struct GridData {
    pub cart: (i32, i32, i32),
    pub di: f64,
    pub dj: f64,
    pub dk: f64,
    pub por: f64,
    pub permi: f64,
    pub permj: f64,
    pub permk: f64,
    pub cpor: f64,
    pub prpor: f64,
}

pub fn parse_grid_data(lines: &[String]) -> Option<GridData> {
    let mut grid_data = GridData {
        cart: (0, 0, 0),
        di: 0.0,
        dj: 0.0,
        dk: 0.0,
        por: 0.0,
        permi: 0.0,
        permj: 0.0,
        permk: 0.0,
        cpor: 0.0,
        prpor: 0.0,
    };
    let mut has_cart = false;

    for line in lines {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() || trimmed_line.starts_with("**") {
            continue; // Skip empty lines and commentary lines
        }

        let parts: Vec<&str> = trimmed_line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let keyword = parts[0].trim_start_matches('*').to_uppercase();

        if keyword == "GRID" {
            if parts.len() < 5 {
                continue;
            }

            let grid_kind = parts[1].trim_start_matches('*').to_uppercase();
            if grid_kind == "CART" || grid_kind == "CORNER" {
                grid_data.cart = (
                    parts[2].parse().ok()?,
                    parts[3].parse().ok()?,
                    parts[4].parse().ok()?,
                );
                has_cart = true;
            }
        }
    }

    if has_cart {
        Some(grid_data)
    } else {
        None
    }
}