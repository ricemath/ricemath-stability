with AUnit.Test_Cases;
with Fixture_Reader;
with Ricemath_Stability;

--  Test code: the comparison rules of the Rust replay helper.

package Replay
  with SPARK_Mode => Off  --  Replay compares IEEE floating-point results.
is

   --  Route O: |y - o| <= k * eps * scale. Route X, where the row has x:
   --  |y - x| <= k * eps * scale + |x - o|. A NaN result fails.
   function Passes
     (R : Fixture_Reader.Row; Y, Eps : Long_Float) return Boolean;

   --  The rows of the function and method in the table.
   function Count
     (T : Fixture_Reader.Table; Name, Method : String) return Natural;

   generic
      type Real is digits <>;
   package For_Real is
      type Values is array (Positive range <>) of Real;
      type Result (Success : Boolean := False) is record
         Length : Natural range 0 .. Fixture_Reader.Max_Args := 0;
         case Success is
            when True =>
               Items : Values (1 .. Fixture_Reader.Max_Args);

            when False =>
               Fault : Ricemath_Stability.Error;
         end case;
      end record;
      type Report is record
         Rows, Error_Rows, X_Rows, Failures : Natural := 0;
         First_Failure                      : Natural := 0;
         Worst                              : Long_Float := 0.0;
      end record;
      --  Evaluate returns all components. Row.Index is zero-based, as in Rust.
      function Run
        (T            : Fixture_Reader.Table;
         Name, Method : String;
         Evaluate     :
           not null access function (R : Fixture_Reader.Row) return Result)
         return Report;
   end For_Real;
   generic
      type Real is digits <>;
   package Real_Tests is
      type Test is new AUnit.Test_Cases.Test_Case with null record;
      overriding
      procedure Register_Tests (T : in out Test);
      overriding
      function Name (T : Test) return AUnit.Message_String;
   end Real_Tests;

end Replay;
