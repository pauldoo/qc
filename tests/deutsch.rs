use qc::{assert_aeq, braket::Ket, complex::Complex, matrix::Matrix, measurement::{Measurement, likihood, one_bit_ignore, one_bit_projection}, operators::{self, Operator, controlled_not, hadamard, identity, not}, quantum_state::{QuantumState, Qubit}};

fn seq<const N: usize>(
    input: &QuantumState<N>,
    ops: &[&Operator<N>],
    measurement: &Measurement<N>
) -> f64 {
    let mut state: Ket<N> = input.as_ref().clone();

    for op in ops {
        state = op.as_ref() * &state
    }

    likihood(&QuantumState::new(state), measurement)
}


/**
 * Detect if a one bit function is balanced or constant.
 * 
 * In order to be operators, the one bit function is represented
 * as a 2 qubit operation where:
 * `x' <- x`
 * `y' <- f(x) xor y`
 */
#[test]
fn deutsch() {
    let zero_bit = Qubit::in_state(0);

    let input: QuantumState<4> = QuantumState::<4>::new(zero_bit.as_ref().tensor(zero_bit.as_ref()).into());

    let pre: Operator<4> = Operator::<4>::new((
       (hadamard().as_ref().tensor(hadamard().as_ref())) *
       (identity::<2>().as_ref().tensor(not().as_ref())).into()).into());

    let post: Operator<4> = Operator::<4>::new(
       hadamard().as_ref().tensor(identity::<2>().as_ref()).into()
    );

    let measurement:Measurement<4> = Measurement::<4>::new(
        one_bit_projection(1).as_ref().tensor(one_bit_ignore().as_ref()).into() 
    );

    // Constant, f(x) = 0
    let f00: Operator<4> = Operator::new(
        identity::<2>().as_ref().tensor(identity::<2>().as_ref()).into()
    );

    // Balanced, f(x) = x
    let f01: Operator<4> = operators::controlled_not();

    // Balanced, f(x) = not x
    let f10: Operator<4> = Operator::<4>::new(
        &(identity::<2>().as_ref().tensor(not().as_ref())) *
        controlled_not().as_ref()
    );

    // Constant, f(x) = 1
    let f11: Operator<4> = Operator::new(
        identity::<2>().as_ref().tensor(not().as_ref()).into()
    );


    assert_aeq(&0.0,
        &seq(&input, &[&pre, &f00, &post], &measurement)
    );
    assert_aeq(&1.0,
        &seq(&input, &[&pre, &f01, &post], &measurement)
    );
    assert_aeq(&1.0,
        &seq(&input, &[&pre, &f10, &post], &measurement)
    );
    assert_aeq(&0.0,
        &seq(&input, &[&pre, &f11, &post], &measurement)
    );

}