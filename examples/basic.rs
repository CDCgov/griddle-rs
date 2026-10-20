use griddler::{Experiment, product};

#[derive(PartialEq, Debug)]
#[product]
struct Parameters {
    #[factor(R0)]
    r0: f64,

    #[factor(Gamma)]
    gamma: f64,

    #[factor(Fixed)]
    population_size: f64,
    simulation_duration: f64,
}

fn main() {
    let r0s = Experiment::<R0>::from_values(vec![0.9, 1.0, 1.1]);
    let gammas = Experiment::<Gamma>::from_values(vec![1.0, 2.0]);
    let fixed = Experiment::<Fixed>::from(vec![Fixed {
        population_size: 1.0,
        simulation_duration: 100.0,
    }]);
    let parameters: Vec<Parameters> = (r0s * gammas * fixed).map_into().into_inner();

    assert_eq!(parameters.len(), 6);
    assert_eq!(
        parameters[0],
        Parameters {
            r0: 0.9,
            gamma: 1.0,
            population_size: 1.0,
            simulation_duration: 100.0
        }
    );
}
