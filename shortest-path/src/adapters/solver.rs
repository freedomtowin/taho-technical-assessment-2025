use serde::Serialize;
use anyhow::{bail, Context, Result};
use good_lp::{
    constraint, default_solver, variable, variables, Expression, Solution,
    SolverModel, Variable,
};

use std::collections::{HashMap, HashSet};
use crate::domain::{ShortestPathPayload, GraphRouteData, ShortestPathRepo};
use thiserror::Error;
use std::future::Future;
use std::pin::Pin;

#[derive(Error, Debug)]
pub enum GoodLpError {
    #[error("Failed to create GoodLp solver")]
    CreateError(#[from] GoodLpCreateError),
    
    #[error("Failed to solve optimization problem")]
    SolveError(#[from] GoodLpSolveError),
}

#[derive(Error, Debug)]
pub enum GoodLpCreateError {
    #[error("No routes provided")]
    NoRoutes,
    
    #[error("Origin '{origin}' not found in graph")]
    OriginNotInGraph { origin: String },
    
    #[error("Destination '{destination}' not found in graph")]
    DestinationNotInGraph { destination: String },
}

#[derive(Error, Debug)]
pub enum GoodLpSolveError {
    #[error("MILP solver failed to find a solution")]
    SolverFailed(#[from] good_lp::ResolutionError),
    
    #[error("No outgoing arc selected from origin; graph may be disconnected")]
    GraphDisconnected,
}

#[derive(Debug, Serialize)]
pub struct GoodLpResult {
    /// Sum of distances of the chosen arcs
    pub total_distance: f64,
    /// Ordered list of city names from origin to destination
    pub ordered_path: Vec<String>,
    /// Ordered edges with their distances (convenient for display/JSON)
    pub edges: Vec<PathEdge>,
}

#[derive(Debug, Serialize)]
pub struct PathEdge {
    pub from: String,
    pub to: String,
    pub distance: i32,
}


/// GoodLp 
#[derive(Debug, Clone)]
pub struct GoodLpSolver {}

impl GoodLpSolver {
    pub fn new() -> Self {
        Self {}
    }
    pub fn solve(&self, payload: ShortestPathPayload) -> Result<GoodLpResult, GoodLpError> {
        let model = GoodLpModel::new(payload.clone()).map_err(GoodLpError::CreateError)?;
        model.solve().map_err(GoodLpError::SolveError) 
    }
}

/// Encapsulated MILP shortest-path builder/solver.
#[derive(Debug, Clone)]
pub struct GoodLpModel {
    origin: String,
    destination: String,
    routes: Vec<GraphRouteData>,
    cities: HashSet<String>,
}

impl GoodLpModel {
    /// Constructor: initialize the graph from a parsed payload.
    pub fn new(payload: ShortestPathPayload) -> Result<Self, GoodLpCreateError> {
        let origin = payload.query.origin;
        let destination = payload.query.destination;
        let routes = payload.routes;

        if routes.is_empty() {
            return Err(GoodLpCreateError::NoRoutes);
        }

        let mut cities: HashSet<String> = HashSet::new();
        for r in &routes {
            cities.insert(r.source.clone());
            cities.insert(r.destination.clone());
        }

        if !cities.contains(&origin) {
            return Err(GoodLpCreateError::OriginNotInGraph { origin });
        }
        
        if !cities.contains(&destination) {
            return Err(GoodLpCreateError::DestinationNotInGraph { destination });
        }

        Ok(Self {
            origin,
            destination,
            routes,
            cities,
        })
    }

    /// Solve the shortest path MILP on this graph.
    ///
    /// Formulation:
    ///   Variables: x_(u,v) ∈ {0,1}
    ///   Minimize ∑ distance(u,v) * x_(u,v)
    ///   Flow conservation:
    ///       origin: out - in =  1
    ///       dest:   out - in = -1
    ///       else:   out - in =  0
    pub fn solve(&self) -> Result<GoodLpResult, GoodLpSolveError> {
        // Decision variables: x[(u,v)] ∈ {0,1}
        let mut vars = variables!();
        let mut x: HashMap<(String, String), Variable> = HashMap::new();

        for r in &self.routes {
            let name = format!(
                "x_{}_{}",
                r.source.replace(' ', "_"),
                r.destination.replace(' ', "_")
            );
            let v = vars.add(variable().binary().name(name));
            x.insert((r.source.clone(), r.destination.clone()), v);
        }

        // Objective
        let mut obj = Expression::from(0.0);
        for r in &self.routes {
            let var = x[&(r.source.clone(), r.destination.clone())];
            obj = obj + (r.distance as f64) * var;
        }

        // Build model
        let mut model = vars.minimise(obj).using(default_solver);

        // Flow constraints
        for c in &self.cities {
            let mut outflow = Expression::from(0.0);
            let mut inflow = Expression::from(0.0);

            for r in self.routes.iter().filter(|r| &r.source == c) {
                outflow = outflow + x[&(r.source.clone(), r.destination.clone())];
            }
            for r in self.routes.iter().filter(|r| &r.destination == c) {
                inflow = inflow + x[&(r.source.clone(), r.destination.clone())];
            }

            if c == &self.origin {
                model = model.with(constraint!(outflow - inflow == 1));
            } else if c == &self.destination {
                model = model.with(constraint!(outflow - inflow == -1));
            } else {
                model = model.with(constraint!(outflow - inflow == 0));
            }
        }

        // Solve
        let solution = model
            .solve()?;

        // Extract chosen arcs & total
        let mut chosen_succ: HashMap<String, String> = HashMap::new();
        let mut total = 0.0;

        for r in &self.routes {
            let var = x[&(r.source.clone(), r.destination.clone())];
            let val = solution.value(var);
            if val > 0.5 {
                chosen_succ.insert(r.source.clone(), r.destination.clone());
                total += r.distance as f64;
            }
        }

        if self.origin != self.destination && !chosen_succ.contains_key(&self.origin) {
            return Err(GoodLpSolveError::GraphDisconnected);
        }

        // Reconstruct ordered path
        let mut ordered_path = Vec::new();
        let mut current = self.origin.clone();
        ordered_path.push(current.clone());

        // Safeguard: walk at most |cities| steps
        for _ in 0..=self.cities.len() {
            if current == self.destination {
                break;
            }
            match chosen_succ.get(&current).cloned() {
                Some(next) => {
                    ordered_path.push(next.clone());
                    current = next;
                }
                None => break,
            }
        }

        // Build ordered edges with distances
        let mut edges = Vec::new();
        for pair in ordered_path.windows(2) {
            let (u, v) = (&pair[0], &pair[1]);
            let dist = self
                .routes
                .iter()
                .find(|r| &r.source == u && &r.destination == v)
                .map(|r| r.distance)
                .unwrap_or(0);
            edges.push(PathEdge {
                from: u.clone(),
                to: v.clone(),
                distance: dist,
            });
        }

        Ok(GoodLpResult {
            total_distance: total,
            ordered_path,
            edges,
        })
    }
}

impl ShortestPathRepo for GoodLpSolver {
    fn get_shortest_path(
        &self,
        req: ShortestPathPayload,
    ) -> impl Future<Output = Result<GoodLpResult, GoodLpError>> + Send {
        async move {
            self.solve(req)
        }
    }
}
