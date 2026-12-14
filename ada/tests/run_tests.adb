with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Ricemath_Stability.Generic_Results;
with Real_Tests;

procedure Run_Tests is
   package Float_Results is new Ricemath_Stability.Generic_Results (Float);
   package Long_Results is
     new Ricemath_Stability.Generic_Results (Long_Float);
   package Float_Tests is new Real_Tests (Float, Float_Results);
   package Long_Tests is new Real_Tests (Long_Float, Long_Results);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Float_Tests.Test);
      S.Add_Test (new Long_Tests.Test);
      return S;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
begin
   Run (Reporter, Status);
   if Status /= AUnit.Success then
      raise Program_Error with "Ada tests failed";
   end if;
end Run_Tests;
