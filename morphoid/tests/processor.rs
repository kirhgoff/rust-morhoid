use morphoid::{Action, Entity, Genome, Settings, World, GENOME_LENGTH};

#[test]
fn integration_updates_genome_states() {
    let settings = Settings {
        steps_per_turn: 5,
        reproduce_cost: 0,
        attack_damage: 4,
        ..Settings::prod()
    };

    let mut world = World::new(2, 1, settings);

    let plant = Genome::new_plant();
    let hash = plant.id;
    world.set_cell(0, 0, plant);

    let plant2 = Genome::new_plant();
    let hash2 = plant2.id;
    world.set_cell(1, 0, plant2);

    for i in 0..10 {
        world.tick();
        assert_eq!(world.cell(hash).gene_index, 5 * (i + 1));
        assert_eq!(world.cell(hash2).gene_index, 5 * (i + 1));
    }

    for _ in 0..GENOME_LENGTH {
        world.tick();
    }
}

#[test]
fn integration_test_update_health() {
    let mut world = World::prod(1, 1);
    let plant = Genome::new_plant();
    world.set_cell(0, 0, plant);

    world.apply(&[Action::UpdateHealth {
        x: 0,
        y: 0,
        delta: -100,
    }]);

    match world.entity_at(0, 0) {
        Entity::Corpse(_) => {}
        _ => panic!("cell should be dead here"),
    }
}
