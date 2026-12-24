Plan: inspect matlab/ bindings and prior JS/Perl uncertain work; check whether MATLAB uncertain is already done.
- read mex_core.c, C uncertain header; next: design MEX struct handling
- design: struct path in mex_core.c via generated propagate wrappers in gen_mex.py; wrapper .m routes struct; tests in matlab/tests + docs
- wrote gen_mex.py propagate wrappers, mex_core.c evaluate_record, call.m routing; next build mex w/ octave and test
