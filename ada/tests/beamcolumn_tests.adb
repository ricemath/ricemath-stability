with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Beamcolumn;
package body Beamcolumn_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   package B is new Ricemath_Stability.Beamcolumn (Real);
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Runner is new Replay.For_Real (Real);
   use Ricemath_Stability;
   Suffix : constant String :=
     (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   Eps    : constant Real := Real'Model_Epsilon;
   type Numbers is array (Positive range <>) of Real;
   type Call is access function (P : Real) return B.Result;
   type Calls is array (Positive range <>) of Call;
   --  Fixed members first, then pinned: limits are 4 and 1.
   Fixed_Moment : constant Calls :=
     [B.Amplification_Fixed_Uniform_End'Access,
      B.Amplification_Fixed_Uniform_Mid'Access,
      B.Amplification_Fixed_Point_Load'Access];
   Deflection   : constant Calls :=
     [B.Deflection_Amplification_Uniform_Load'Access,
      B.Deflection_Amplification_Point_Load'Access,
      B.Deflection_Amplification_Fixed_Uniform_Load'Access,
      B.Deflection_Amplification_Fixed_Point_Load'Access];

   All_Calls    : constant Calls := Fixed_Moment & Deflection;

   function Evaluate (R : Fixture_Reader.Row) return Runner.Result is
      P    : constant Real := Real (R.Args (1));
      Name : constant String := Fixture_Reader.Name_Of (R);
      V    : B.Result;
   begin
      if Name = "amplification_uniform_load" then
         V := B.Amplification_Uniform_Load (P);
      elsif Name = "amplification_point_load" then
         V := B.Amplification_Point_Load (P);
      elsif Name = "amplification_end_moments" then
         V := B.Amplification_End_Moments (P, Real (R.Args (2)));
      elsif Name = "amplification_fixed_uniform_end" then
         V := B.Amplification_Fixed_Uniform_End (P);
      elsif Name = "amplification_fixed_uniform_mid" then
         V := B.Amplification_Fixed_Uniform_Mid (P);
      elsif Name = "amplification_fixed_point_load" then
         V := B.Amplification_Fixed_Point_Load (P);
      elsif Name = "deflection_amplification_uniform_load" then
         V := B.Deflection_Amplification_Uniform_Load (P);
      elsif Name = "deflection_amplification_point_load" then
         V := B.Deflection_Amplification_Point_Load (P);
      elsif Name = "deflection_amplification_fixed_uniform_load" then
         V := B.Deflection_Amplification_Fixed_Uniform_Load (P);
      else
         V := B.Deflection_Amplification_Fixed_Point_Load (P);
      end if;
      return (if V.Success then (True, 1, [1 => V.Value, others => 0.0])
              else (False, 0, V.Fault));
   end Evaluate;

   --  Replay every row of the named functions; all must pass.
   procedure Rows (Path : String; Names : String; Count, Errors : Natural) is
      Table  : constant Fixture_Reader.Table :=
        Fixture_Reader.Read_File (Path & Suffix);
      Total  : Natural := 0;
      Errs   : Natural := 0;
      Failed : Natural := 0;
      Start  : Positive := Names'First;
      procedure One (Name : String) is
         Report : constant Runner.Report :=
           Runner.Run (Table, Name, "-", Evaluate'Access);
      begin
         Total := Total + Report.Rows;
         Errs := Errs + Report.Error_Rows;
         Failed := Failed + Report.Failures;
      end One;
   begin
      Assert (Table.Ok, Path & ": " & Fixture_Reader.Reason_Of (Table));
      for I in Names'Range loop
         if Names (I) = ',' then
            One (Names (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      One (Names (Start .. Names'Last));
      Assert (Total = Count and then Errs = Errors and then Failed = 0,
              Path & " replay " & Names);
   end Rows;

   procedure Bad (R : B.Result; Name, Reason : String) is
   begin
      Assert (not R.Success and then R.Fault = Invalid (Name, Reason),
              "input " & Name & ": " & Reason);
   end Bad;

   procedure Inputs is
      Nan : constant Real := H.Nan;
   begin
      for I in All_Calls'Range loop
         Bad (All_Calls (I) (-0.1), "p", "must be finite and not negative");
         Bad (All_Calls (I) (Nan), "p", "must be finite");
         Bad (All_Calls (I) (4.0), "p",
              (if I = 4 or else I = 5 then "must be less than 1"
               else "must be less than 4"));
      end loop;
      Bad (B.Amplification_Uniform_Load (1.0), "p", "must be less than 1");
      Bad (B.Amplification_Point_Load (1.0), "p", "must be less than 1");
      Bad (B.Amplification_End_Moments (1.0, 2.0), "p",
           "must be less than 1");
      Bad (B.Amplification_End_Moments (0.5, 1.5), "beta",
           "must be in [-1, 1]");
      Bad (B.Amplification_End_Moments (0.5, Nan), "beta", "must be finite");
   end Inputs;

   --  Given p near zero, every factor is exactly one; and it rises with p.
   procedure Properties is
      Ps   : constant Numbers (1 .. 5) := [0.01, 0.405, 0.406, 0.5, 0.999];
      Prev : Real;
      V    : Real;
      Limit : Real;
   begin
      for I in All_Calls'Range loop
         Limit := (if I <= 3 or else I >= 6 then 4.0 else 1.0);
         for P of Numbers'[0.0, H.Min_Positive, H.Min_Positive * Eps] loop
            Assert (All_Calls (I) (P).Value = 1.0, "limit one");
         end loop;
         Prev := 1.0;
         for P of Ps loop
            V := All_Calls (I) (P * Limit).Value;
            Assert (H.Is_Finite (V) and then V > Prev, "rises");
            Prev := V;
         end loop;
         Assert (All_Calls (I) (Limit - 2.0 * Eps).Value > Prev, "near limit");
      end loop;
      V := B.Amplification_Fixed_Uniform_End (1.0E-6).Value;
      Assert
        (abs (V - (1.0 + 1.0E-6 * H.Pi * H.Pi / 60.0))
         <= 1.0E-12 / 20.0 + 4.0 * Eps, "fixed end small load");
      V := B.Amplification_Uniform_Load (0.3).Value;
      Assert (abs (V - 1.4410743349258552) < 1.0E-5, "uniform value");
      Assert (B.Amplification_End_Moments (0.0, 0.5).Value = 1.0, "zero p");
   end Properties;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Fixed_Names : constant String :=
        "amplification_fixed_uniform_end,amplification_fixed_uniform_mid,"
        & "amplification_fixed_point_load";
      Defl_Names  : constant String :=
        "deflection_amplification_uniform_load,"
        & "deflection_amplification_point_load,"
        & "deflection_amplification_fixed_uniform_load,"
        & "deflection_amplification_fixed_point_load";
   begin
      Rows ("tests/fixtures/cases", "amplification_uniform_load", 14, 3);
      Rows ("tests/fixtures/cases", "amplification_point_load", 14, 3);
      Rows ("tests/fixtures/cases", "amplification_end_moments", 59, 3);
      Rows ("tests/data/beamcolumn_fixed", Fixed_Names, 48, 12);
      Rows ("tests/data/beamcolumn_deflection", Defl_Names, 28, 16);
      Inputs;
      Properties;
   end Run;
end Beamcolumn_Tests;
