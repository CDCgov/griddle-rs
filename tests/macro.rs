use griddler::{Experiment, struct_product};

struct_product! {
    #[derive(Clone)]
    struct A {
        brn: f64,
    }
    #[derive(Clone)]
    struct B {
        gamma: f64
    }
    #[derive(Clone)]
    struct C {
        population_size: f64,
        simulation_duration: f64,
    }

    pub product P;
}

#[test]
fn product_converts_experiment_with_from() {
    let brns: Vec<A> = vec![0.9, 1.0, 1.1]
        .into_iter()
        .map(|brn| A { brn })
        .collect();
    let gammas: Vec<B> = vec![1.0, 2.0]
        .into_iter()
        .map(|gamma| B { gamma })
        .collect();
    let fixed = C {
        population_size: 1.0,
        simulation_duration: 100.0,
    };

    let products: Vec<P> =
        P::from(Experiment::from(brns) * Experiment::from(gammas) * Experiment::from_one(fixed))
            .collect();

    assert_eq!(products.len(), 3 * 2);
    assert_eq!(products[0].brn, 0.9);
    assert_eq!(products[0].gamma, 1.0);
    assert_eq!(products[0].population_size, 1.0);
    assert_eq!(products[0].simulation_duration, 100.0);

    assert_eq!(products[1].brn, 0.9);
    assert_eq!(products[1].gamma, 2.0);
    assert_eq!(products[1].population_size, 1.0);
    assert_eq!(products[1].simulation_duration, 100.0);

    assert_eq!(products[2].brn, 1.0);
    assert_eq!(products[2].gamma, 1.0);
}

#[test]
fn product_converts_added_product_expressions() {
    let products: Vec<P> = P::from(
        (Experiment::from_one(A { brn: 0.9 })
            * Experiment::from_one(B { gamma: 1.0 })
            * Experiment::from_one(C {
                population_size: 1.0,
                simulation_duration: 100.0,
            }))
            + (Experiment::from_one(A { brn: 1.1 })
                * Experiment::from_one(B { gamma: 2.0 })
                * Experiment::from_one(C {
                    population_size: 2.0,
                    simulation_duration: 200.0,
                })),
    )
    .collect();

    assert_eq!(products.len(), 2);
    assert_eq!(products[0].brn, 0.9);
    assert_eq!(products[0].gamma, 1.0);
    assert_eq!(products[0].population_size, 1.0);
    assert_eq!(products[1].brn, 1.1);
    assert_eq!(products[1].gamma, 2.0);
    assert_eq!(products[1].simulation_duration, 200.0);
}

#[test]
fn fields_are_public() {
    let value = A { brn: 1.0 };
    assert_eq!(value.brn, 1.0);
}
