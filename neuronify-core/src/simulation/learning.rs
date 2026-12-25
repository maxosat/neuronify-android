//! Pair-based spike-timing-dependent plasticity on excitatory conductance synapses.

use hecs::{Entity, World};
use neuronify_engine::units::{Millivolts, Milliseconds};

use super::model::ending_kinetics;
use super::Engine;
use crate::components::{Connection, ConductanceSynapse};

/// How much one perfectly timed pair changes the strength.
const POTENTIATION: f64 = 0.05;
const DEPRESSION: f64 = 0.0525;
const WINDOW_MS: f64 = 20.0;
const MINIMUM: f64 = 0.2;
const MAXIMUM: f64 = 3.0;

struct LastSpike(Milliseconds);

/// Arrival before the target cell fires strengthens a synapse, arrival after weakens it.
pub fn learn(world: &mut World, engine: &Engine) {
    let mut spikes = engine.spikes().to_vec();
    if spikes.is_empty() {
        return;
    }
    spikes.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap_or(std::cmp::Ordering::Equal));

    let synapses: Vec<(Entity, Entity, Entity)> = world
        .query::<(Entity, &Connection)>()
        .with::<&ConductanceSynapse>()
        .iter()
        .filter_map(|(id, c)| Some((id, c.from, engine.soma_of(c.to)?)))
        .filter(|&(_, from, _)| ending_kinetics(world, from).reversal > Millivolts(-30.0))
        .collect();

    for spike in spikes {
        for &(synapse, pre, post) in &synapses {
            let change = if spike.entity == pre {
                -DEPRESSION * closeness(world, post, spike.time)
            } else if spike.entity == post {
                POTENTIATION * closeness(world, pre, spike.time)
            } else {
                continue;
            };
            if change == 0.0 {
                continue;
            }
            if let Ok(mut connection) = world.get::<&mut Connection>(synapse) {
                let old = connection.strength;
                // Never pull a hand-set strength to a bound in a single step.
                connection.strength = (old + change).clamp(old.min(MINIMUM), old.max(MAXIMUM));
            }
        }
        let _ = world.insert_one(spike.entity, LastSpike(spike.time));
    }
}

fn closeness(world: &World, other: Entity, now: Milliseconds) -> f64 {
    let Ok(last) = world.get::<&LastSpike>(other) else {
        return 0.0;
    };
    let gap = now.0 - last.0 .0;
    if gap > 0.0 {
        (-gap / WINDOW_MS).exp()
    } else {
        0.0
    }
}
