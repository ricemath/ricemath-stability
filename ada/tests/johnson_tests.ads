with AUnit.Test_Cases;
--  Replay and mechanics checks of the Johnson and LTB packages.
generic
   type Real is digits <>;
package Johnson_Tests with
    SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Johnson_Tests;
