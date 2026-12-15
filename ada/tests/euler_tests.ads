with AUnit.Test_Cases;

--  Replay and mechanics checks for each supported precision.

generic
   type Real is digits <>;
package Euler_Tests with
    SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Euler_Tests;
