with AUnit.Test_Cases;
--  Fixture replay and Rust alignment properties in each precision.

generic
   type Real is digits <>;
package Alignment_Tests with
    SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Alignment_Tests;
