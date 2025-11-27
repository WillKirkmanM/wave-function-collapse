use rand::seq::IndexedRandom;
use rand::rng;

// --- 1. Data Structures ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TileType {
    Sea,
    Coast,
    Land,
    Mountain,
}

// Directions for neighbor checking
const DIRECTIONS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)]; // Up, Down, Left, Right

#[derive(Clone, Debug)]
struct Cell {
    // If true, this TileType is still possible for this cell
    options: Vec<bool>, 
    collapsed: bool,
}

impl Cell {
    fn new(total_options: usize) -> Self {
        Self {
            options: vec![true; total_options],
            collapsed: false,
        }
    }

    // Entropy: The number of remaining possible options.
    fn entropy(&self) -> usize {
        self.options.iter().filter(|&&valid| valid).count()
    }
}

struct WfcGrid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    // Rules: rules[TileA][TileB] = true if TileB can act as a neighbor to TileA
    adjacency_rules: Vec<Vec<bool>>, 
    tile_types: Vec<TileType>,
}

impl WfcGrid {
    fn new(width: usize, height: usize) -> Self {
        // Define our tiles
        let tiles = vec![TileType::Sea, TileType::Coast, TileType::Land, TileType::Mountain];
        let count = tiles.len();

        // Initialize Adjacency Matrix (All false initially)
        let mut rules = vec![vec![false; count]; count];

        // Define Rules (Who can touch whom?)
        // Helper closure to set symmetric rules
        let mut allow = |t1: usize, t2: usize| {
            rules[t1][t2] = true;
            rules[t2][t1] = true;
        };

        // Indices: 0=Sea, 1=Coast, 2=Land, 3=Mountain
        allow(0, 0); // Sea touches Sea
        allow(0, 1); // Sea touches Coast
        allow(1, 1); // Coast touches Coast
        allow(1, 2); // Coast touches Land
        allow(2, 2); // Land touches Land
        allow(2, 3); // Land touches Mountain
        allow(3, 3); // Mountain touches Mountain
        // Note: Sea(0) cannot touch Land(2) or Mountain(3)

        Self {
            width,
            height,
            cells: vec![Cell::new(count); width * height],
            adjacency_rules: rules,
            tile_types: tiles,
        }
    }

    fn get_index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    fn get_coords(&self, index: usize) -> (usize, usize) {
        (index % self.width, index / self.width)
    }

    // --- 2. The Collapse Step ---
    // Find the cell with the fewest options left (lowest entropy)
    fn get_min_entropy_cell(&self) -> Option<usize> {
        let mut min_entropy = usize::MAX;
        let mut candidates = Vec::new();

        for (i, cell) in self.cells.iter().enumerate() {
            if !cell.collapsed {
                let entropy = cell.entropy();
                if entropy == 0 {
                    return None; // Contradiction encountered (0 options left)
                }
                
                if entropy < min_entropy {
                    min_entropy = entropy;
                    candidates.clear();
                    candidates.push(i);
                } else if entropy == min_entropy {
                    candidates.push(i);
                }
            }
        }
        
        // Randomly pick one of the best candidates
        candidates.choose(&mut rng()).copied()
    }

    fn collapse(&mut self, index: usize) {
        let cell = &mut self.cells[index];
        let valid_indices: Vec<usize> = cell.options
            .iter()
            .enumerate()
            .filter_map(|(i, &valid)| if valid { Some(i) } else { None })
            .collect();

        if let Some(&chosen) = valid_indices.choose(&mut rng()) {
            // Set all options to false except the chosen one
            for i in 0..cell.options.len() {
                cell.options[i] = i == chosen;
            }
            cell.collapsed = true;
        }
    }

    // --- 3. The Propagation Step ---
    fn propagate(&mut self, start_index: usize) {
        let mut stack = vec![start_index];

        while let Some(current_idx) = stack.pop() {
            let (cx, cy) = self.get_coords(current_idx);
            let current_possible_tiles: Vec<usize> = self.cells[current_idx]
                .options.iter().enumerate()
                .filter_map(|(i, &v)| if v { Some(i) } else { None })
                .collect();

            // Check all neighbors
            for &(dx, dy) in &DIRECTIONS {
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;

                if nx >= 0 && ny >= 0 && nx < self.width as isize && ny < self.height as isize {
                    let neighbor_idx = self.get_index(nx as usize, ny as usize);
                    let mut changed = false;

                    // For the neighbor, check if its options are still valid
                    // given the current cell's remaining options.
                    let neighbor_options = self.cells[neighbor_idx].options.clone();
                    
                    for (option_idx, &is_possible) in neighbor_options.iter().enumerate() {
                        if !is_possible { continue; }

                        // Is this neighbor option compatible with ANY of the current cell's possible tiles?
                        let compatible = current_possible_tiles.iter().any(|&cur_tile_idx| {
                            self.adjacency_rules[cur_tile_idx][option_idx]
                        });

                        if !compatible {
                            self.cells[neighbor_idx].options[option_idx] = false;
                            changed = true;
                        }
                    }

                    if changed {
                        stack.push(neighbor_idx);
                    }
                }
            }
        }
    }

    fn run(&mut self) -> bool {
        loop {
            // 1. Find cell with lowest entropy
            let candidate = self.get_min_entropy_cell();
            
            match candidate {
                Some(idx) => {
                    // 2. Collapse it
                    self.collapse(idx);
                    // 3. Propagate constraints
                    self.propagate(idx);
                },
                None => {
                    // Check if success (all collapsed) or failure (contradiction)
                    let all_collapsed = self.cells.iter().all(|c| c.collapsed);
                    return all_collapsed; 
                }
            }
        }
    }

    fn display(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.get_index(x, y);
                let cell = &self.cells[idx];
                
                let symbol = if cell.collapsed {
                    // Find which tile is true
                    let tile_idx = cell.options.iter().position(|&x| x).unwrap();
                    match self.tile_types[tile_idx] {
                        TileType::Sea => " ~ ",
                        TileType::Coast => " . ",
                        TileType::Land => " # ",
                        TileType::Mountain => " ^ ",
                    }
                } else {
                    " ? " // Should not happen if run() returns true
                };
                print!("{}", symbol);
            }
            println!();
        }
    }
}

fn main() {
    let mut grid = WfcGrid::new(20, 10);
    
    println!("Generating map...");
    if grid.run() {
        println!("Success!");
        grid.display();
    } else {
        println!("Contradiction reached! (Algorithm painted itself into a corner).");
        println!("In a full implementation, we would backtrack or restart.");
    }
}