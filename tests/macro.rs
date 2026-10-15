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
fn product_converts_with_from() {
    let brns: Vec<A> = vec![0.9, 1.0, 1.1]
        .into_iter()
        .map(|brn| A { brn })
        .collect();
    let gammas: Vec<B> = vec![1.0, 2.0]
        .into_iter()
        .map(|gamma| B { gamma })
        .collect();
    let fixed = vec![C {
        population_size: 1.0,
        simulation_duration: 100.0,
    }];

    let my_experiment = Experiment::from(brns) * Experiment::from(gammas) * Experiment::from(fixed);

    let products: Vec<P> = my_experiment.into_iter().map(P::from).collect();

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
fn fields_are_public() {
    let value = A { brn: 1.0 };
    assert_eq!(value.brn, 1.0);
}
