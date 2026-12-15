with AUnit.Test_Cases;
--  Replay and Rust-test ports of the secant functions for each precision.
generic
   type Real is digits <>;
package Secant_Tests with
    SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Secant_Tests;
