with AUnit.Test_Cases;
with Ricemath_Stability.Generic_Results;

--  The tests that run for one float type.
generic
   type Real is digits <>;
   with package Results is new Ricemath_Stability.Generic_Results (Real);
package Real_Tests is
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;
end Real_Tests;
