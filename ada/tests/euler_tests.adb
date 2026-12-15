with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Reader;
with Replay;
with Ricemath_Stability.Euler;
with Ricemath_Stability.Float_Helpers;

package body Euler_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   package E is new Ricemath_Stability.Euler (Real);
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Runner is new Replay.For_Real (Real);
   use Ricemath_Stability;
   Suffix : constant String :=
     (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   type Numbers is array (Positive range <>) of Real;

   function Evaluate (R : Fixture_Reader.Row) return Runner.Result is
      A : Numbers (1 .. 7);
      V : E.Result;
      function Arg (I : Positive) return Real
      is (A (I));
   begin
      for I in A'Range loop
         A (I) := Real (R.Args (I));
      end loop;
      if Fixture_Reader.Name_Of (R) = "euler_load" then
         V := E.Euler_Load (Arg (1), Arg (2), Arg (3));
      elsif Fixture_Reader.Name_Of (R) = "euler_stress" then
         V := E.Euler_Stress (Arg (1), Arg (2));
      elsif Fixture_Reader.Name_Of (R) = "euler_slenderness" then
         V := E.Euler_Slenderness (Arg (1), Arg (2));
      elsif Fixture_Reader.Name_Of (R) = "euler_load_foundation" then
         V := E.Euler_Load_Foundation (Arg (1), Arg (2), Arg (3), Arg (4));
      else
         V :=
           E.Stepped_Column_Factor
             (Arg (1), Arg (2), Arg (3), Arg (4), Arg (5), Arg (6), Arg (7));
      end if;
      if not V.Success then
         return (Success => False, Length => 0, Fault => V.Fault);
      end if;
      return
        (Success => True,
         Length  => V.Length,
         Items   => [1 => V.Value, 2 => V.Waves, others => 0.0]);
   end Evaluate;

   --  Given all Euler rows, when replayed, then both routes and errors pass.
   procedure Rows (Path, Name : String; Count, Errors : Natural) is
      Table : constant Fixture_Reader.Table :=
        Fixture_Reader.Read_File (Path & Suffix);
      Stats : constant Runner.Report :=
        Runner.Run (Table, Name, "-", Evaluate'Access);
   begin
      Assert (Table.Ok, Path & ": " & Fixture_Reader.Reason_Of (Table));
      Assert
        (Stats.Rows = Count and then Stats.Error_Rows = Errors,
         Name & " row counts");
      Assert
        (Stats.Failures = 0,
         Name
         & " first failure row"
         & Stats.First_Failure'Image
         & " worst eps"
         & Stats.Worst'Image);
   end Rows;

   function Value (R : E.Result) return Real is
   begin
      Assert (R.Success, "expected success");
      return R.Value;
   end Value;

   procedure Near (Got, Want : Real; Factor : Real := 16.0) is
   begin
      Assert
        (abs (Got - Want) <= Factor * Real'Epsilon * abs Want,
         "mechanics property");
   end Near;

   procedure Bad (R : E.Result; Name, Reason : String) is
   begin
      Assert
        (not R.Success and then R.Fault.Kind = Invalid_Input,
         "expected invalid input " & Name);
      Assert
        (Display (R.Fault) = "invalid input " & Name & ": " & Reason,
         "input name and reason");
   end Bad;

   --  Given each invalid argument, checks report the first name and reason.
   procedure Inputs is
      A      : Numbers (1 .. 7);
      Bads   : constant Numbers := [0.0, -1.0, H.Nan, H.Infinity];
      Names  : constant array (1 .. 7) of String (1 .. 2) :=
        ["e ", "i1", "l1", "n1", "i2", "l2", "n2"];
      Reason : constant String := "must be finite and greater than 0";
   begin
      for I in A'Range loop
         for B of Bads loop
            A := [others => 1.0];
            A (I) := B;
            Bad
              (E.Stepped_Column_Factor
                 (A (1), A (2), A (3), A (4), A (5), A (6), A (7)),
               (if I = 1 then "e" else Names (I)),
               (if H.Is_Finite (B) then Reason else "must be finite"));
         end loop;
      end loop;
      Bad (E.Euler_Load (0.0, 0.0, 0.0), "e", Reason);
      Bad (E.Euler_Load (1.0, H.Nan, 0.0), "i", "must be finite");
      Bad (E.Euler_Load (1.0, 1.0, -1.0), "l_eff", Reason);
      Bad (E.Euler_Stress (1.0, H.Infinity), "slenderness", "must be finite");
      Bad (E.Euler_Slenderness (1.0, 0.0), "stress", Reason);
      Bad (E.Euler_Load_Foundation (0.0, 1.0, 1.0, 0.0), "e", Reason);
      Bad (E.Euler_Load_Foundation (1.0, 0.0, 1.0, 0.0), "i", Reason);
      Bad (E.Euler_Load_Foundation (1.0, 1.0, 0.0, 0.0), "l", Reason);
      Bad
        (E.Euler_Load_Foundation (1.0, 1.0, 1.0, -1.0),
         "k_f",
         "must be finite and not negative");
      if Real'Machine_Mantissa = 24 then
         declare
            Load       : constant E.Result :=
              E.Euler_Load (1.0E30, 1.0E30, 1.0);
            Foundation : constant E.Result :=
              E.Euler_Load_Foundation (1.0E30, 1.0E30, 1.0, 0.0);
         begin
            Assert
              (not Load.Success and then Load.Fault.Kind = Not_Finite,
               "load overflow");
            Assert
              (not Foundation.Success
               and then Foundation.Fault.Kind = Not_Finite,
               "foundation overflow");
         end;
      end if;
   end Inputs;

   --  Given changed geometry or stress, mechanics relations remain true.
   procedure Properties is
      Stresses : constant Numbers := [1.0, 100.0, 250.0, 1.0E4];
      Splits   : constant Numbers := [0.25, 1.0, 4.0];
      P        : constant Real := Value (E.Euler_Load (2.0E5, 1.0E6, 3000.0));
      S        : constant Real := Value (E.Euler_Stress (2.0E5, 50.0));
      Base     : constant Real :=
        Value (E.Stepped_Column_Factor (200.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.2));
   begin
      for Stress of Stresses loop
         Near
           (Value
              (E.Euler_Stress
                 (2.0E5, Value (E.Euler_Slenderness (2.0E5, Stress)))),
            Stress,
            4.0);
      end loop;
      Near (P, 4.0 * Value (E.Euler_Load (2.0E5, 1.0E6, 6000.0)), 4.0);
      Near (S, 4.0 * Value (E.Euler_Stress (2.0E5, 100.0)), 4.0);
      Near
        (Value (E.Euler_Load (3.0, 1.0, 10.0)),
         4.0 * Value (E.Euler_Stress (3.0, 20.0)),
         4.0);
      for Split of Splits loop
         Near
           (Value
              (E.Stepped_Column_Factor
                 (200.0, 3.0, Split, 1.0, 3.0, 1.0, 1.0)),
            Value (E.Euler_Load (200.0, 3.0, 2.0 * (Split + 1.0))));
      end loop;
      Assert
        (Value (E.Stepped_Column_Factor (200.0, 2.0, 1.0, 1.0, 1.0, 1.0, 0.2))
         > Base,
         "base stiffness monotonicity");
      Assert
        (Value (E.Stepped_Column_Factor (200.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.2))
         > Base,
         "top stiffness monotonicity");
   end Properties;

   --  Zero support gives Euler; increasing support stiffens the column.
   procedure Foundation_Properties is
      Zero  : constant E.Result :=
        E.Euler_Load_Foundation (200.0E9, 8.0E-6, 4.0, 0.0);
      Low   : constant Real :=
        Value (E.Euler_Load_Foundation (200.0E9, 8.0E-6, 4.0, 1.0E5));
      High  : constant Real :=
        Value (E.Euler_Load_Foundation (200.0E9, 8.0E-6, 4.0, 1.0E6));
      Long  : constant Real :=
        Value (E.Euler_Load_Foundation (200.0E9, 8.0E-6, 1.0E8, 1.0E6));
      Limit : constant Real := 2.0 * Math.Sqrt (1.0E6 * 200.0E9 * 8.0E-6);
   begin
      Assert (Zero.Success and then Zero.Waves = 1.0, "zero half wave");
      Assert
        (Value (Zero) = Value (E.Euler_Load (200.0E9, 8.0E-6, 4.0)),
         "zero foundation load");
      Assert (High >= Low, "foundation stiffness monotonicity");
      Near
        (Long,
         Limit,
         (if Real'Machine_Mantissa = 24 then 4.0 else 1.0E-7 / Real'Epsilon));
      Assert (Long >= Limit * (1.0 - 8.0 * Real'Epsilon), "foundation limit");
   end Foundation_Properties;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Rows
        ("tests/fixtures/cases",
         "euler_load",
         12,
         (if Real'Machine_Mantissa = 24 then 5 else 4));
      Rows
        ("tests/fixtures/cases",
         "euler_stress",
         25,
         (if Real'Machine_Mantissa = 24 then 4 else 3));
      Rows ("tests/fixtures/cases", "euler_slenderness", 9, 3);
      Rows ("tests/data/foundation", "euler_load_foundation", 17, 5);
      Rows ("tests/data/stepped_column", "stepped_column_factor", 26, 8);
      Inputs;
      Properties;
      Foundation_Properties;
   end Run;
end Euler_Tests;
