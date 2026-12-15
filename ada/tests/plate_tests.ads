with AUnit.Test_Cases;
--  Replay and mechanics checks of the Plate and Torsional packages.
generic
   type Real is digits <>;
package Plate_Tests with
    SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Plate_Tests;
