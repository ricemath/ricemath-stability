with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Secant;
package body Secant_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   package S is new Ricemath_Stability.Secant (Real);
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Runner is new Replay.For_Real (Real);
   use Ricemath_Stability;
   Suffix : constant String :=
     (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   type Numbers is array (Positive range <>) of Real;

   function Evaluate (R : Fixture_Reader.Row) return Runner.Result is
      A    : Numbers (1 .. 5);
      V    : S.Result;
      Name : constant String := Fixture_Reader.Name_Of (R);
   begin
      for I in A'Range loop
         A (I) := Real (R.Args (I));
      end loop;
      if Name = "secant_max_stress" then
         V := S.Secant_Max_Stress (A (1), A (2), A (3), A (4));
      elsif Name = "secant_yield_stress" then
         V := S.Secant_Yield_Stress (A (1), A (2), A (3), A (4));
      elsif Name = "secant_max_stress_unequal" then
         V := S.Secant_Max_Stress_Unequal (A (1), A (2), A (3), A (4), A (5));
      else
         V :=
           S.Secant_Yield_Stress_Unequal (A (1), A (2), A (3), A (4), A (5));
      end if;
      if not V.Success then
         return (Success => False, Length => 0, Fault => V.Fault);
      end if;
      return (True, 1, [1 => V.Value, others => 0.0]);
   end Evaluate;

   --  Given the rows of two functions, when replayed, then all pass.
   procedure Rows
     (Path, First, Second : String; N1, N2, Errors : Natural)
   is
      Table : constant Fixture_Reader.Table :=
        Fixture_Reader.Read_File (Path & Suffix);
      One   : constant Runner.Report :=
        Runner.Run (Table, First, "-", Evaluate'Access);
      Two   : constant Runner.Report :=
        Runner.Run (Table, Second, "-", Evaluate'Access);
   begin
      Assert (Table.Ok, Path & ": " & Fixture_Reader.Reason_Of (Table));
      Assert (One.Rows = N1 and then Two.Rows = N2, "secant row counts");
      Assert (One.Error_Rows + Two.Error_Rows = Errors, "secant error rows");
      Assert (One.Failures = 0, First & " replay failure" & One.First_Failure'Image);
      Assert (Two.Failures = 0, Second & " replay failure" & Two.First_Failure'Image);
   end Rows;

   procedure Bad (R : S.Result; Name, Reason : String) is
   begin
      Assert (not R.Success and then R.Fault.Kind = Invalid_Input
              and then Display (R.Fault) =
                "invalid input " & Name & ": " & Reason, "input error " & Name);
   end Bad;

   --  Port of the Rust test inputs_are_checked, with more cases.
   procedure Inputs is
      Pos : constant String := "must be finite and greater than 0";
      Neg : constant String := "must be finite and not negative";
      Euler : constant String := "must be less than the Euler stress";
   begin
      Bad (S.Secant_Max_Stress (-1.0, 1.0, 1.0, 0.0), "sigma", Neg);
      Bad (S.Secant_Max_Stress (1.0, 1.0, 4.0, 0.1), "sigma", Euler);
      Bad (S.Secant_Max_Stress (1.0, 1.0, 1.0, H.Nan), "ecc", "must be finite");
      Bad (S.Secant_Max_Stress (1.0, 0.0, 1.0, 0.1), "e", Pos);
      Bad (S.Secant_Max_Stress (1.0, 1.0, H.Infinity, 0.1), "slenderness",
           "must be finite");
      Bad (S.Secant_Yield_Stress (1.0, 1.0, 1.0, 0.0), "ecc", Pos);
      Bad (S.Secant_Yield_Stress (1.0, 0.0, 1.0, 0.1), "e", Pos);
      Bad (S.Secant_Yield_Stress (0.0, 1.0, 1.0, 0.1), "yield_stress", Pos);
      Bad (S.Secant_Max_Stress_Unequal (1.0, 1.0, 1.0, 0.5, 0.3), "ecc_a",
           "absolute value must not exceed ecc_b");
      Bad (S.Secant_Max_Stress_Unequal (1.0, 1.0, 1.0, 0.0, -0.1), "ecc_b", Neg);
      Bad (S.Secant_Max_Stress_Unequal (1.0, 1.0, 1.0, H.Nan, 0.3), "ecc_a",
           "must be finite");
      Bad (S.Secant_Yield_Stress_Unequal (1.0, 1.0, 1.0, 0.5, 0.3), "ecc_a",
           "absolute value must not exceed ecc_b");
      Bad (S.Secant_Yield_Stress_Unequal (1.0, 1.0, 0.0, 0.0, 0.3), "slenderness", Pos);
   end Inputs;

   --  Port of yield_stress_is_below_both_limits and the doc examples.
   procedure Properties is
      Slender : constant S.Result := S.Secant_Yield_Stress (250.0, 2.0E5, 316.0, 0.1);
      Short   : constant S.Result := S.Secant_Yield_Stress (250.0, 2.0E5, 20.0, 0.1);
      Plain   : constant S.Result := S.Secant_Max_Stress (100.0, 2.0E5, 80.0, 0.0);
      Yld     : constant S.Result := S.Secant_Yield_Stress (250.0, 2.0E5, 100.0, 0.25);
      Euler   : constant Real := (H.Pi / 80.0) * (H.Pi / 80.0) * 2.0E5;
      Near    : constant S.Result := S.Secant_Max_Stress (0.99 * Euler, 2.0E5, 80.0, 0.01);
      Dbl     : constant S.Result :=
        S.Secant_Max_Stress_Unequal (100.0, 2.0E5, 80.0, -0.3, 0.3);
      Eq      : constant S.Result :=
        S.Secant_Max_Stress_Unequal (100.0, 2.0E5, 80.0, 0.3, 0.3);
      Same    : constant S.Result := S.Secant_Max_Stress (100.0, 2.0E5, 80.0, 0.3);
      Half    : constant S.Result :=
        S.Secant_Yield_Stress_Unequal (250.0, 2.0E5, 80.0, -1.0, 1.0);
   begin
      Assert (Slender.Success and then Slender.Value > 0.0
              and then Slender.Value < 19.8, "slender column below Euler");
      Assert (Short.Success and then Short.Value > 200.0
              and then Short.Value < 250.0, "short column below yield");
      Assert (Plain.Success and then Plain.Value = 100.0, "no eccentricity");
      Assert (Yld.Success, "yield root");
      Assert (abs (S.Secant_Max_Stress (Yld.Value, 2.0E5, 100.0, 0.25).Value
                   - 250.0) < (if Real'Machine_Mantissa = 24 then 1.0E-2 else 1.0E-9),
              "yield round trip");
      Assert (Near.Success and then Near.Value > 2.0 * Euler, "near Euler");
      Assert (Dbl.Success and then abs (Dbl.Value - 130.0) < 1.0E-3,
              "double curvature");
      Assert (Eq.Success and then Eq.Value = Same.Value, "equal ends bits");
      Assert (Half.Success and then abs (Half.Value - 125.0) < 1.0E-3,
              "opposite ends yield");
   end Properties;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Rows ("tests/fixtures/cases", "secant_max_stress",
            "secant_yield_stress", 101, 64, 9);
      Rows ("tests/data/secant_unequal", "secant_max_stress_unequal",
            "secant_yield_stress_unequal", 197, 61, 33);
      Inputs;
      Properties;
   end Run;
end Secant_Tests;
