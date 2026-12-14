with Ricemath_Stability.Generic_Results;
with Real_Tests;

package body All_Suites is

   package Float_Results is
     new Ricemath_Stability.Generic_Results (Float);
   package Long_Results is
     new Ricemath_Stability.Generic_Results (Long_Float);
   package Float_Tests is new Real_Tests (Float, Float_Results);
   package Long_Tests is new Real_Tests (Long_Float, Long_Results);

   Float_Case : aliased Float_Tests.Test;
   Long_Case  : aliased Long_Tests.Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Float_Case'Access);
      Result.Add_Test (Long_Case'Access);
      return Result;
   end Suite;

end All_Suites;
