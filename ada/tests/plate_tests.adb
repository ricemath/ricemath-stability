with Ricemath_Stability.Float_Helpers;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Stability.Plate;
with Ricemath_Stability.Torsional;
package body Plate_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package P is new Ricemath_Stability.Plate (Real);
   package T is new Ricemath_Stability.Torsional (Real);
   package Runner is new Replay.For_Real (Real);
   use Ricemath_Stability;
   Suffix : constant String :=
     (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   type Numbers is array (Positive range <>) of Real;

   function Wrap (Value : Real) return Runner.Result
   is (True, 1, [1 => Value, others => 0.0]);
   function Fail (Fault : Error) return Runner.Result
   is (False, 0, Fault);

   function Evaluate (R : Fixture_Reader.Row) return Runner.Result is
      A    : Numbers (1 .. 6);
      Name : constant String := Fixture_Reader.Name_Of (R);
      V    : P.Result;
      Pair : P.Pair_Result;
      W    : T.Result;
   begin
      for I in A'Range loop
         A (I) := Real (R.Args (I));
      end loop;
      if Name = "torsional_load" then
         W := T.Torsional_Load (A (1), A (2), A (3), A (4), A (5), A (6));
      elsif Name = "flexural_torsional_symmetric" then
         W := T.Flexural_Torsional_Symmetric (A (1), A (2), A (3));
      elsif Name = "flexural_torsional_load" then
         W := T.Flexural_Torsional_Load
           (A (1), A (2), A (3), A (4), A (5), A (6));
      elsif Name = "plate_critical_stress" then
         V := P.Plate_Critical_Stress (A (1), A (2), A (3), A (4), A (5));
         return (if V.Success then Wrap (V.Value) else Fail (V.Fault));
      elsif Name = "plate_k_compression_free_edge" then
         V := P.Plate_K_Compression_Free_Edge (A (1), A (2));
         return (if V.Success then Wrap (V.Value) else Fail (V.Fault));
      else
         if Name = "plate_k_compression" then
            Pair := P.Plate_K_Compression (A (1));
         elsif Name = "plate_k_biaxial" then
            Pair := P.Plate_K_Biaxial (A (1), A (2));
         else
            Pair := P.Plate_K_Compression_Clamped (A (1));
         end if;
         return
           (if Pair.Success
            then (True, 2, [1 => Pair.K, 2 => Pair.M, others => 0.0])
            else Fail (Pair.Fault));
      end if;
      return (if W.Success then Wrap (W.Value) else Fail (W.Fault));
   end Evaluate;

   --  Given all rows of one function, when replayed, then none fails.
   procedure Rows (Path, Name : String) is
      Table : constant Fixture_Reader.Table :=
        Fixture_Reader.Read_File (Path & Suffix);
      Stats : constant Runner.Report :=
        Runner.Run (Table, Name, "-", Evaluate'Access);
   begin
      Assert (Table.Ok, Path & ": " & Fixture_Reader.Reason_Of (Table));
      Assert (Stats.Rows > 0 and then Stats.Failures = 0,
              Name & " replay failure" & Stats.First_Failure'Image);
   end Rows;

   procedure Bad (Ok : Boolean; Fault : Error; Name, Reason : String) is
   begin
      Assert (not Ok and then Fault.Kind = Invalid_Input
              and then Display (Fault) = "invalid input " & Name & ": "
                & Reason, "input error " & Name);
   end Bad;

   --  Given plate inputs, coefficients follow the mechanics.
   procedure Plate_Properties is
      Pos : constant String := "must be finite and greater than 0";
      Sq  : constant P.Pair_Result := P.Plate_K_Compression (1.0);
      Two : constant P.Pair_Result := P.Plate_K_Compression (2.0);
      Bi  : constant P.Pair_Result := P.Plate_K_Biaxial (1.0, 0.0);
      Cl  : P.Pair_Result;
      Fe  : P.Result;
      St  : constant P.Result :=
        P.Plate_Critical_Stress (4.0, 2.0E5, 0.3, 1.0, 100.0);
      Fault_Pair : constant P.Pair_Result := P.Plate_K_Compression (0.0);
      Fault_Phi  : constant P.Pair_Result := P.Plate_K_Biaxial (1.0, 3.0);
      Fault_Nu   : constant P.Result :=
        P.Plate_Critical_Stress (1.0, 1.0, 0.6, 1.0, 1.0);
      Fault_Free : constant P.Result :=
        P.Plate_K_Compression_Free_Edge (1.0, -0.1);
      Tol : constant Real := 16.0 * Real'Model_Epsilon;
      Seen_Alpha : Natural := 0;
   begin
      Assert (Sq.Success and then Sq.K = 4.0 and then Sq.M = 1.0,
              "square plate K is 4");
      Assert (Two.Success and then Two.K = 4.0 and then Two.M = 2.0,
              "alpha 2 buckles in two waves");
      Assert (Bi.Success and then Bi.K = 4.0, "biaxial at phi 0");
      Assert (St.Success and then abs (St.Value - 4.0 * H.Pi * H.Pi * 2.0E5
              / (12.0 * (1.0 - 0.09)) / 1.0E4) <= Tol * St.Value,
              "plate critical stress");
      Bad (Fault_Pair.Success, Fault_Pair.Fault, "alpha", Pos);
      Bad (Fault_Phi.Success, Fault_Phi.Fault, "phi",
           "must be finite and at most 2");
      Bad (Fault_Nu.Success, Fault_Nu.Fault, "nu",
           "must be finite, greater than -1 and at most 1/2");
      Bad (Fault_Free.Success, Fault_Free.Fault, "nu",
           "must be nonnegative");
      --  Port: clamped coefficient stays near 6.97 at large alpha.
      for Alpha of Numbers'[1.0, 1000.0, 2000.0] loop
         Cl := P.Plate_K_Compression_Clamped (Alpha);
         Assert (Cl.Success and then Cl.K > 6.0 and then Cl.K < 20.0
                 and then Cl.M >= 1.0 and then Real'Floor (Cl.M) = Cl.M,
                 "clamped coefficient bound");
      end loop;
      Cl := P.Plate_K_Compression_Clamped (Real'Last);
      Assert (not Cl.Success and then Cl.Fault.Kind /= Invalid_Input,
              "huge alpha is not converged");
      --  Port: a free edge residual with no root gives an alpha error.
      for I in 1 .. 80 loop
         for J in 0 .. 10 loop
            Fe := P.Plate_K_Compression_Free_Edge
              (0.0125 * Real (I), 0.05 * Real (J));
            if not Fe.Success then
               Assert (Fe.Fault.Kind = Invalid_Input
                       and then Fe.Fault.Name (1 .. Fe.Fault.Name_Length)
                         = "alpha", "free edge error names alpha");
               Seen_Alpha := Seen_Alpha + 1;
            end if;
         end loop;
      end loop;
      Assert (Seen_Alpha >= 20, "free edge no-root rows" & Seen_Alpha'Image);
   end Plate_Properties;

   --  Given torsional inputs, the closed forms and the error order hold.
   procedure Torsional_Properties is
      Pos : constant String := "must be finite and greater than 0";
      Tol : constant Real := 16.0 * Real'Model_Epsilon;
      L   : constant T.Result :=
        T.Torsional_Load (2.0 * 80_000.0, 80_000.0, 2.0, 0.0, 3_000.0, 4.0);
      S   : constant T.Result :=
        T.Flexural_Torsional_Symmetric (5.0, 5.0, 1.0);
      Z   : constant T.Result :=
        T.Flexural_Torsional_Load (3.0, 5.0, 4.0, 0.0, 0.0, 2.0);
      C   : constant T.Result :=
        T.Flexural_Torsional_Load (3.0, 5.0, 4.0, 1.0, 1.0, 2.0);
      Eq  : constant T.Result :=
        T.Flexural_Torsional_Load (3.0, 5.0, 4.0, 1.5, 1.5, 2.0);
      Hi  : constant T.Result :=
        T.Flexural_Torsional_Symmetric (100.0, 200.0, 0.5);
      Nan : constant Real := H.Nan;
   begin
      Assert (L.Success and then abs (L.Value - 10_000.0) <= Tol * 10_000.0,
              "pure torsion without warping");
      Assert (S.Success and then S.Value = 5.0, "h of one gives P");
      Assert (Z.Success and then Z.Value = 3.0, "zero offsets give the min");
      Assert (C.Success and then C.Value < 3.0, "offsets lower the load");
      Assert (Hi.Success and then Hi.Value < 100.0, "coupling lowers Py");
      Bad (Eq.Success, Eq.Fault, "r0", "must satisfy r0^2 > x0^2 + y0^2");
      Bad (T.Torsional_Load (0.0, 0.0, 0.0, -1.0, 0.0, 0.0).Success,
           T.Torsional_Load (0.0, 0.0, 0.0, -1.0, 0.0, 0.0).Fault, "e", Pos);
      Bad (T.Torsional_Load (1.0, 1.0, 1.0, -1.0, 1.0, 1.0).Success,
           T.Torsional_Load (1.0, 1.0, 1.0, -1.0, 1.0, 1.0).Fault, "cw",
           "must be finite and not negative");
      Bad (T.Torsional_Load (1.0, 1.0, 1.0, 0.0, Nan, 1.0).Success,
           T.Torsional_Load (1.0, 1.0, 1.0, 0.0, Nan, 1.0).Fault, "l_z",
           "must be finite");
      Bad (T.Flexural_Torsional_Symmetric (1.0, 1.0, 1.5).Success,
           T.Flexural_Torsional_Symmetric (1.0, 1.0, 1.5).Fault, "h",
           "must be at most 1");
      Bad (T.Flexural_Torsional_Symmetric (1.0, 1.0, 0.0).Success,
           T.Flexural_Torsional_Symmetric (1.0, 1.0, 0.0).Fault, "h", Pos);
      Bad (T.Flexural_Torsional_Load (1.0, 1.0, 1.0, Nan, 0.0, 1.0).Success,
           T.Flexural_Torsional_Load (1.0, 1.0, 1.0, Nan, 0.0, 1.0).Fault,
           "x0", "must be finite");
      Assert (T.Torsional_Load
                (Real'Last, Real'Last, Real'Last, 1.0, 1.0, Real'Small)
              .Fault.Kind = Not_Finite, "torsional overflow");
   end Torsional_Properties;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Rows ("tests/fixtures/cases", "plate_k_compression");
      Rows ("tests/fixtures/cases", "plate_k_biaxial");
      Rows ("tests/fixtures/cases", "plate_critical_stress");
      Rows ("tests/data/plate_clamped", "plate_k_compression_clamped");
      Rows ("tests/data/plate_free", "plate_k_compression_free_edge");
      Rows ("tests/fixtures/cases", "torsional_load");
      Rows ("tests/fixtures/cases", "flexural_torsional_symmetric");
      Rows ("tests/fixtures/cases", "flexural_torsional_load");
      Plate_Properties;
      Torsional_Properties;
   end Run;
end Plate_Tests;
