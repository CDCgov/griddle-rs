use griddler::{Experiment, product};

#[derive(Debug, PartialEq)]
#[product]
struct Intervention {
    #[factor(StartTime)]
    start_time: f64,

    #[factor(Efficacy)]
    efficacy: f64,
}

#[derive(Debug, PartialEq)]
#[product]
struct Parameters {
    #[factor(R0)]
    r0: f64,

    #[factor(Gamma)]
    gamma: f64,

    #[factor(InterventionChoice)]
    intervention: Option<Intervention>,

    #[factor(Fixed)]
    population_size: f64,
    simulation_duration: f64,
}

fn main() {
    let start_times = Experiment::<StartTime>::from_values(vec![10.0, 20.0]);
    let efficacies = Experiment::<Efficacy>::from_values(vec![0.2, 0.5]);

    let interventions: Experiment<InterventionChoice> =
        (start_times * efficacies).map(|x| InterventionChoice {
            intervention: Some(x.into()),
        });
    let no_intervention = Experiment::new(vec![InterventionChoice { intervention: None }]);

    let intervention_experiment = no_intervention + interventions;

    let fixed = Experiment::<Fixed>::from(vec![Fixed {
        population_size: 1.0,
        simulation_duration: 100.0,
    }]);

    let r0s = Experiment::<R0>::from_values(vec![0.9, 1.1]);
    let gammas = Experiment::<Gamma>::from_values(vec![1.0, 2.0]);

    let parameters: Vec<Parameters> = (fixed * r0s * gammas * intervention_experiment)
        .map_into()
        .into_inner();

    assert_eq!(parameters.len(), 2 * 2 * (1 + 2 * 2));
}
