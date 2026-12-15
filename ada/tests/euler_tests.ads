with AUnit.Test_Cases;

--  Replay and mechanics checks for each supported precision.

generic
   type Real is digits <>;
procedure Euler_Tests (T : in out AUnit.Test_Cases.Test_Case'Class);
