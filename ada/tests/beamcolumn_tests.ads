with AUnit.Test_Cases;
generic
   type Real is digits <>;
package Beamcolumn_Tests with
    SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Beamcolumn_Tests;
