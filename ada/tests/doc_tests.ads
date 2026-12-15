with AUnit.Test_Cases;
with AUnit;

--  Test code: docs/ada.md names every public function and keeps the example.

package Doc_Tests
  with SPARK_Mode => Off  --  The tests read text files.
is
   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;
end Doc_Tests;
