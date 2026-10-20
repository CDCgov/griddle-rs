use griddler::{Experiment, Product, product};

#[derive(Debug, PartialEq)]
#[product]
pub struct Parameters {
    #[factor(R0, derives(Debug, PartialEq))]
    pub r0: f64,

    #[factor(Gamma)]
    pub gamma: f64,

    #[factor(Fixed1)]
    pub population_size: usize,
    pub simulation_duration: f64,
}

#[test]
fn scalar_vector_into_experiment() {
    let values = vec![0.9, 1.0, 1.1];
    let ex = Experiment::<R0>::from_values(values);
    let structs: Vec<R0> = ex.into_iter().collect();
    assert_eq!(structs[0], R0 { r0: 0.9 });
}

#[test]
fn struct_vector_into_experiment() {
    let v = vec![R0 { r0: 1.0 }];
    let e: Experiment<R0> = v.clone().into();
    let structs: Vec<R0> = e.into_iter().collect();
    assert_eq!(structs, v);
}

#[test]
fn scalar_constituents_and_grouping_work() {
    let r0s = Experiment::<R0>::from_values(vec![0.9, 1.0, 1.1]);
    let gammas = Experiment::<Gamma>::from_values(vec![1.0, 2.0]);
    let fixed: Experiment<Fixed1> = vec![Fixed1::new(1, 100.0)].into();

    let products = r0s * gammas * fixed;
    let values: Vec<Parameters> = products.map_into().into_inner();

    assert_eq!(values.len(), 6);
    assert_eq!(
        values[0],
        Parameters {
            r0: 0.9,
            gamma: 1.0,
            population_size: 1,
            simulation_duration: 100.0
        }
    );
}

#[test]
fn multiplication_is_canonical() {
    let r0s = Experiment::<R0>::from_values(vec![1.0]);
    let gammas = Experiment::<Gamma>::from_values(vec![2.0]);
    let left: Experiment<Product<(R0, Gamma)>> = r0s.clone() * gammas.clone();
    let right: Experiment<Product<(R0, Gamma)>> = gammas * r0s;
    assert_eq!(left.len(), 1);
    assert_eq!(right.len(), 1);
}

#[product]
pub struct Intervention {
    #[factor(StartTime)]
    pub start_time: f64,

    #[factor(Efficacy)]
    pub efficacy: f64,
}

#[product]
pub struct Parameters2 {
    // this name is ugly but I need to avoid conflict with the R0 above
    #[factor(R02)]
    pub r0: f64,

    #[factor(Gamma2)]
    pub gamma: f64,

    #[factor(InterventionChoice)]
    pub intervention: Option<Intervention>,

    #[factor(Fixed2)]
    pub population_size: f64,
    pub simulation_duration: f64,
}

#[test]
fn independent_products_can_be_composed() {
    let start_times = Experiment::<StartTime>::from_values(vec![10.0, 20.0]);
    let efficacies = Experiment::<Efficacy>::from_values(vec![0.2, 0.5]);
    let intervention_subgrid: Experiment<Intervention> = (start_times * efficacies).map_into();

    let no_intervention = Experiment::new(vec![InterventionChoice { intervention: None }]);
    let interventions: Experiment<InterventionChoice> =
        intervention_subgrid.map(|intervention| InterventionChoice {
            intervention: Some(intervention),
        });
    let intervention_experiment = no_intervention + interventions;

    let fixed: Experiment<Fixed2> = vec![Fixed2::new(1.0, 100.0)].into();
    let r0_experiment: Experiment<R02> = Experiment::from_values(vec![0.9_f64, 1.1]);
    let gamma_experiment = Experiment::<Gamma2>::from_values(vec![1.0, 2.0]);

    let products = fixed * r0_experiment * gamma_experiment * intervention_experiment;
    let values: Vec<Parameters2> = products.map_into().into_inner();

    // 2 values of R0, 2 for gamma, and 5 for interventions: 1 with none, then
    // 2 for each value of start time and efficacy
    assert_eq!(values.len(), 2 * 2 * (1 + 2 * 2));
    // there is one with None intervention
    assert!(values.iter().any(|value| value.intervention.is_none()));
    // there is one with Some intervention and particular values
    assert!(values.iter().any(|value| {
        value.intervention.as_ref().is_some_and(|intervention| {
            intervention.start_time == 10.0 && intervention.efficacy == 0.2
        })
    }));
}
