use crate::action::Action;
use crate::direction::Direction;
use crate::genome::{
    GenomeId, ATTACK, DEFILE, GENOME_LENGTH, MOVE, PHOTOSYNTHESIS, REPRODUCE, SENSE, TURN,
};
use crate::world::{Coords, Entity, World};

pub fn run_genome(world: &World, x: Coords, y: Coords, id: GenomeId) -> (Vec<Action>, usize) {
    let cell = world.cell(id);
    let genes = &cell.genome.genes;
    let settings = &world.settings;

    let mut actions: Vec<Action> = Vec::new();
    let mut index = cell.gene_index;

    for _ in 0..settings.steps_per_turn {
        let gene = genes[index];

        match gene {
            DEFILE => {
                actions.push(Action::Defile {
                    x,
                    y,
                    damage: settings.defile_damage,
                });
                index += 1
            }
            ATTACK => {
                actions.push(Action::Attack {
                    x,
                    y,
                    damage: settings.attack_damage,
                });
                index += 1
            }
            REPRODUCE => {
                actions.push(Action::Reproduce { x, y });
                index += 1
            }
            PHOTOSYNTHESIS => {
                actions.push(Action::UpdateHealth {
                    x,
                    y,
                    delta: settings.photosynthesis_adds,
                });
                index += 1
            }
            MOVE => {
                actions.push(Action::Move { x, y });
                index += 1
            }
            TURN => {
                let new_direction = genes[normalize_index(index + 1)] % Direction::SIZE;
                actions.push(Action::Rotate {
                    x,
                    y,
                    by: new_direction,
                });
                index += 2
            }
            SENSE => {
                actions.push(Action::UpdateHealth {
                    x,
                    y,
                    delta: settings.sense_cost,
                });
                let target = world
                    .looking_at(x, y)
                    .map(|(tx, ty)| world.entity_at(tx, ty));
                index = match target {
                    Some(Entity::Nothing) => genes[normalize_index(index + 1)],
                    Some(Entity::Cell(_)) => genes[normalize_index(index + 2)],
                    _ => index + 3,
                }
            }
            _ => {
                index = gene;
            }
        }

        if index >= GENOME_LENGTH {
            index = normalize_index(index)
        }
    }

    (actions, index)
}

fn normalize_index(index: usize) -> usize {
    index % GENOME_LENGTH
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::Genome;
    use crate::settings::Settings;

    #[test]
    fn sense_jumps_by_target() {
        let settings = Settings::zero();
        let mut world = World::new(2, 1, settings);

        let mut genome = Genome::new_plant();
        genome.mutate(0, SENSE);
        genome.mutate(1, 40);
        genome.mutate(2, 50);
        let hash = genome.id;
        world.set_cell_facing(0, 0, genome, Direction::East);

        world.set_nothing(1, 0);
        world.tick();
        assert_eq!(world.cell(hash).gene_index, 40);

        world.cells.get_mut(&hash).unwrap().gene_index = 0;
        world.set_cell(1, 0, Genome::new_plant());
        world.tick();
        assert_eq!(world.cell(hash).gene_index, 50);

        world.cells.get_mut(&hash).unwrap().gene_index = 0;
        world.set_corpse(1, 0, 10);
        world.tick();
        assert_eq!(world.cell(hash).gene_index, 3);
    }
}
