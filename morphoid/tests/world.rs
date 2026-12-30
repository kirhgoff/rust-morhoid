use morphoid::{Action, Direction, Entity, Genome, Settings, World, ATTACK, REPRODUCE, TURN};

#[test]
fn integration_test_it_reproduces() {
    let settings = Settings {
        photosynthesis_adds: 5,
        initial_cell_health: 10,
        reproduce_cost: -6,
        ..Settings::prod()
    };

    let initial_cell_health = settings.initial_cell_health;

    let new_value = settings.initial_cell_health + settings.reproduce_cost;

    let mut world = World::new(2, 1, settings);

    let plant = Genome::new_yeast();
    let genome_id = plant.id;

    world.set_nothing(0, 0);
    world.set_cell_facing(1, 0, plant, Direction::West);

    world.tick();

    let current_health = world.cell_at(1, 0).unwrap().health;

    assert_eq!(new_value, current_health);

    match world.entity_at(0, 0) {
        Entity::Cell(another) => assert_ne!(another, genome_id),
        _ => panic!("new cell was not reproduced"),
    }

    assert_eq!(world.cell_at(0, 0).unwrap().health, initial_cell_health);
}

#[test]
fn integration_test_and_then_there_were_none() {
    let settings = Settings {
        attack_cost: 1,
        attack_damage: 100,
        corpse_decay: 0,
        ..Settings::prod()
    };
    let mut world = World::new(3, 3, settings);

    for x in 0..3 {
        for y in 0..3 {
            if x != 1 || y != 1 {
                world.set_cell(x, y, Genome::new_plant());
            }
        }
    }

    let mut genome = Genome::new_predator();
    for i in (0..27).step_by(3) {
        genome.mutate(i, ATTACK);
        genome.mutate(i + 1, TURN);
        genome.mutate(i + 2, 1);
    }

    world.set_cell_facing(1, 1, genome, Direction::North);

    for _ in 0..15 {
        world.tick()
    }

    for x in 0..3 {
        for y in 0..3 {
            if (x, y) != (1, 1) {
                assert!(
                    matches!(world.entity_at(x, y), Entity::Corpse(_)),
                    "victim at ({x}, {y}) survived"
                );
            }
        }
    }

    assert!(
        matches!(world.entity_at(1, 1), Entity::Cell(_)),
        "the killer must survive"
    );
}

#[test]
fn integration_test_plant_reproduce_if_have_enough() {
    let settings = Settings {
        reproduce_cost: 0,
        ..Settings::prod()
    };

    let mut world = World::new(2, 1, settings);
    let mut plant = Genome::new_plant();
    plant.mutate(1, REPRODUCE);
    let hash = plant.id;

    world.set_cell_facing(0, 0, plant, Direction::East);
    world.set_nothing(1, 0);

    world.tick();

    assert!(
        matches!(world.entity_at(1, 0), Entity::Nothing),
        "new cell should not have been created yet"
    );

    world.tick();

    match world.entity_at(1, 0) {
        Entity::Cell(another_hash) => assert_ne!(another_hash, hash),
        _ => panic!("new cell was not reproduced"),
    }
}

#[test]
fn integration_test_order_of_execution_parent_killed() {
    let mut world = World::new(3, 1, Settings::zero());

    world.set_cell_facing(1, 0, Genome::new_yeast(), Direction::West);
    world.set_cell_facing(2, 0, Genome::new_predator(), Direction::West);

    world.apply(&[
        Action::Attack {
            x: 2,
            y: 0,
            damage: 100,
        },
        Action::Reproduce { x: 1, y: 0 },
    ]);

    assert!(
        matches!(world.entity_at(1, 0), Entity::Corpse(_)),
        "parent should have been destroyed"
    );

    assert!(
        matches!(world.entity_at(0, 0), Entity::Nothing),
        "nothing should be born"
    );
}

#[test]
fn integration_test_order_of_execution_parent_gives_birth() {
    let settings = Settings::zero();

    let mut world = World::new(3, 1, settings);
    world.set_cell_facing(1, 0, Genome::new_yeast(), Direction::West);
    world.set_cell_facing(2, 0, Genome::new_predator(), Direction::West);

    world.apply(&[
        Action::Reproduce { x: 1, y: 0 },
        Action::Attack {
            x: 2,
            y: 0,
            damage: 100,
        },
    ]);

    assert!(
        matches!(world.entity_at(1, 0), Entity::Corpse(_)),
        "parent should have been destroyed"
    );

    assert!(
        matches!(world.entity_at(0, 0), Entity::Cell(_)),
        "new life should have survived"
    );
}
