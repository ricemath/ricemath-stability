I will implement STAB-LTB-MONOSYMMETRIC in its assigned module, spec, test, oracle generator, and generated data files.
I am checking the existing LTB API and fixture conventions so the additive function matches project style.
I will write the focused test before implementation, generate both data sets from the oracle, then run the focused test and gate.
The first focused test exposed generator domain mistakes: negative beta_x and zero cw are valid; I corrected the generated error cases and reran successfully.
The f64 and f32 replay and the route P mechanics checks pass. I am checking formatting and the repository gate now.
The repository gate completed with GATE GREEN; focused replay and all existing gate checks pass. The implementation and generated oracle data are complete.
