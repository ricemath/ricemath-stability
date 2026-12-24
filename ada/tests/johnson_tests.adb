with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Euler;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Stability.Johnson;
with Ricemath_Stability.Ltb;
package body Johnson_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package E is new Ricemath_Stability.Euler (Real);
   package J is new Ricemath_Stability.Johnson (Real);
   package L is new Ricemath_Stability.Ltb (Real);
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
      A    : Numbers (1 .. 8);
      Name : constant String := Fixture_Reader.Name_Of (R);
      V    : J.Result;
      W    : L.Result;
   begin
      for I in A'Range loop
         A (I) := Real (R.Args (I));
      end loop;
      if Name = "johnson_transition" then
         V := J.Johnson_Transition (A (1), A (2));
      elsif Name = "johnson_stress" then
         V := J.Johnson_Stress (A (1), A (2), A (3));
      elsif Name = "rankine_stress" then
         V := J.Rankine_Stress (A (1), A (2), A (3));
      elsif Name = "tangent_modulus" then
         V := J.Tangent_Modulus (A (1), A (2), A (3), A (4));
      elsif Name = "tangent_modulus_stress" then
         V := J.Tangent_Modulus_Stress (A (1), A (2), A (3), A (4));
      elsif Name = "ltb_moment" then
         W := L.Ltb_Moment (A (1), A (2), A (3), A (4), A (5), A (6),
                            A (7), A (8));
      elsif Name = "ltb_length" then
         W := L.Ltb_Length (A (1), A (2), A (3), A (4), A (5), A (6));
      else
         W := L.Ltb_Moment_Monosymmetric
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
      end if;
      if Name (Name'First .. Name'First + 2) = "ltb" then
         return (if W.Success then Wrap (W.Value) else Fail (W.Fault));
      end if;
      return (if V.Success then Wrap (V.Value) else Fail (V.Fault));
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

   procedure Properties is
      Pos    : constant String := "must be finite and greater than 0";
      Lt     : constant J.Result := J.Johnson_Transition (250.0, 2.0E5);
      S      : constant J.Result := J.Johnson_Stress (250.0, 2.0E5, Lt.Value);
      Moment : constant L.Result :=
        L.Ltb_Moment (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, 3000.0, 1.0, 1.0);
      Span   : constant L.Result :=
        L.Ltb_Length (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, Moment.Value);
      Zero   : constant J.Result := J.Tangent_Modulus (2.0E5, 250.0, 5.0, 0.0);
      Tm     : constant J.Result :=
        J.Tangent_Modulus_Stress (2.0E5, 250.0, 5.0, 100.0);
      Tol    : constant Real := 64.0 * Real'Model_Epsilon;
   begin
      Assert (Lt.Success and then S.Success
              and then abs (S.Value - 125.0) <= Tol * 250.0,
              "Johnson stress is sy/2 at the transition");
      Assert (J.Johnson_Stress (250.0, 2.0E5, 0.0).Value = 250.0,
              "zero slenderness gives yield stress");
      Assert (J.Rankine_Stress (250.0, 2.0E5, 0.0).Value = 250.0,
              "Rankine at zero slenderness");
      Assert (abs (Span.Value - 3000.0) <= Tol * 3000.0,
              "ltb_length inverts ltb_moment");
      Assert (Zero.Success and then Zero.Value = 2.0E5,
              "tangent modulus at zero stress");
      Assert (Tm.Success and then Tm.Value > 0.0 and then Tm.Value < 250.0,
              "tangent modulus stress is below the yield");
      Bad (J.Johnson_Transition (0.0, 1.0).Success,
           J.Johnson_Transition (0.0, 1.0).Fault, "yield_stress", Pos);
      Bad (J.Johnson_Stress (1.0, 1.0, -1.0).Success,
           J.Johnson_Stress (1.0, 1.0, -1.0).Fault, "slenderness",
           "must be finite and not negative");
      Bad (J.Tangent_Modulus (1.0, 1.0, 1.0, 0.0).Success,
           J.Tangent_Modulus (1.0, 1.0, 1.0, 0.0).Fault, "n",
           "must be finite and greater than 1");
      Bad (L.Ltb_Moment (1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0).Success,
           L.Ltb_Moment (1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0).Fault,
           "cw", "must be finite and not negative");
      Bad (L.Ltb_Length (1.0, 1.0, 1.0, 1.0, 0.0, 0.0).Success,
           L.Ltb_Length (1.0, 1.0, 1.0, 1.0, 0.0, 0.0).Fault, "m", Pos);
   end Properties;

   --  Given yield/modulus pairs, both branches meet in value and slope.
   procedure Johnson_Properties is
      Yields : constant Numbers := [250.0, 355.0, 1.0];
      Moduli : constant Numbers := [2.0E5, 2.1E5, 1.0];
      Lt, Stress_At, Left, Right, Step, Want, Slope_J, Slope_E : Real;
      Tol : constant Real := 8.0 * Real'Model_Epsilon;
   begin
      for I in Yields'Range loop
         Lt := J.Johnson_Transition (Yields (I), Moduli (I)).Value;
         Stress_At := J.Johnson_Stress (Yields (I), Moduli (I), Lt).Value;
         Assert (abs (Stress_At - Yields (I) / 2.0) <= Tol * Yields (I),
                 "transition value");
         Left := J.Johnson_Stress
           (Yields (I), Moduli (I), Real'Adjacent (Lt, 0.0)).Value;
         Right := E.Euler_Stress
           (Moduli (I), Real'Adjacent (Lt, Real'Last)).Value;
         Assert (abs (Left - Right) <= Tol * Yields (I),
                 "adjacent transition values");
         --  A larger f32 step limits cancellation in the slope check.
         Step := Lt * (if Real'Machine_Mantissa = 24 then 0.001 else 0.0001);
         Want := -Yields (I) / Lt;
         Slope_J := (Stress_At - J.Johnson_Stress
           (Yields (I), Moduli (I), Lt - Step).Value) / Step;
         Slope_E := (E.Euler_Stress (Moduli (I), Lt + Step).Value
                    - E.Euler_Stress (Moduli (I), Lt).Value) / Step;
         Assert (abs (Slope_J - Want) <= 0.004 * abs Want
                 and then abs (Slope_E - Want) <= 0.004 * abs Want,
                 "transition slopes");
      end loop;
      for Sy of Numbers'[1.0, 250.0, 355.0, 2.4E8] loop
         Assert (J.Johnson_Stress (Sy, 2.0E5, 0.0).Value = Sy,
                 "zero slenderness preserves yield");
      end loop;
      for Slender of Numbers'[1.0, 50.0, 100.0, 300.0] loop
         Stress_At := J.Rankine_Stress (250.0, 2.0E5, Slender).Value;
         Assert (Stress_At < 250.0 and then Stress_At < E.Euler_Stress
                   (2.0E5, Slender).Value, "Rankine below both limits");
      end loop;
   end Johnson_Properties;

   --  Given spans, inversion, monotonicity, zero warping and factors hold.
   procedure Ltb_Properties is
      Tol : constant Real := 16.0 * Real'Model_Epsilon;
      Previous : Real := Real'Last;
      Moment, Back, Limit, Zero, Plus, Minus, Py, C : Real;
   begin
      for Span of Numbers'[100.0, 1000.0, 3000.0, 10000.0] loop
         Moment := L.Ltb_Moment
           (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, Span, 1.0, 1.0).Value;
         Back := L.Ltb_Length
           (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, Moment).Value;
         Assert (abs (Back - Span) <= Tol * Span, "LTB inverse");
         Assert (Moment < Previous, "moment falls with span");
         Previous := Moment;
         Zero := L.Ltb_Moment
           (2.0E5, 8.0E4, 1.0E6, 1.0E4, 0.0, Span, 1.0, 1.0).Value;
         Limit := H.Pi / Span * Math.Sqrt (2.0E5 * 1.0E6 * 8.0E4 * 1.0E4);
         Assert (abs (Zero - Limit) <= Tol * Limit, "torsional limit");
         Zero := L.Ltb_Moment_Monosymmetric
           (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, 0.0, Span).Value;
         Assert (abs (Zero - Moment) <= Tol * Moment, "symmetric limit");
         Py := H.Pi * H.Pi * 2.0E5 * 1.0E6 / (Span * Span);
         C := 1.0E10 / 1.0E6 + 8.0E4 * 1.0E4 / Py;
         for Beta of Numbers'[0.01, 0.1, 1.0] loop
            Plus := L.Ltb_Moment_Monosymmetric
              (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, Beta, Span).Value;
            Minus := L.Ltb_Moment_Monosymmetric
              (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, -Beta, Span).Value;
            Assert (Plus > Zero, "positive flange offset raises moment");
            Assert (abs (Plus * Minus - Py * Py * C)
                    <= 512.0 * Real'Model_Epsilon * abs (Plus * Minus),
                    "opposite offsets product");
         end loop;
      end loop;
      Assert (L.Ltb_Moment
        (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, 3000.0, 0.5, 0.5).Value
        = L.Ltb_Moment
        (2.0E5, 8.0E4, 1.0E6, 1.0E4, 1.0E10, 1500.0, 1.0, 1.0).Value,
        "effective factors scale span exactly");
   end Ltb_Properties;

   --  Given material exponents, stress falls with span and balances Euler.
   procedure Tangent_Properties is
      Stress, Et, Q, Previous : Real;
   begin
      for N of Numbers'[1.01, 2.0, 5.0, 10.0, 25.0, 50.0] loop
         Assert (J.Tangent_Modulus (2.0E5, 250.0, N, 0.0).Value = 2.0E5,
                 "tangent zero stress limit");
         Previous := Real'Last;
         for Slender of Numbers'[5.0, 10.0, 30.0, 50.0, 100.0, 200.0, 300.0]
         loop
            Stress := J.Tangent_Modulus_Stress
              (2.0E5, 250.0, N, Slender).Value;
            Assert (Stress > 0.0 and then Stress < Previous,
                    "tangent stress monotonicity");
            Assert (Stress <= E.Euler_Stress (2.0E5, Slender).Value,
                    "tangent stress below Euler");
            Et := J.Tangent_Modulus (2.0E5, 250.0, N, Stress).Value;
            Q := H.Pi / Slender;
            Assert (abs (Stress - Q * Q * Et)
                    <= 256.0 * Real'Model_Epsilon * Stress,
                    "tangent modulus equilibrium");
            Previous := Stress;
         end loop;
      end loop;
   end Tangent_Properties;

   --  Given invalid arguments, report the first name and the exact reason.
   procedure Input_Order is
      A : Numbers (1 .. 8);
      V : J.Result;
      W : L.Result;
      function Field (I : Positive) return String
      is (case I is
            when 1 => "e", when 2 => "g", when 3 => "iy", when 4 => "j",
            when 5 => "cw", when 6 => "l", when 7 => "k",
            when others => "kw");
   begin
      for Value of Numbers'[-1.0, H.Nan, H.Infinity] loop
         for I in A'Range loop
            A := [others => Value];
            for Prior in 1 .. I - 1 loop
               A (Prior) := 1.0;
            end loop;
            W := L.Ltb_Moment
              (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8));
            Bad (W.Success, W.Fault, Field (I),
                 (if not H.Is_Finite (Value) then "must be finite"
                  elsif I = 5 then "must be finite and not negative"
                  else "must be finite and greater than 0"));
         end loop;
      end loop;
      for Value of Numbers'[H.Nan, H.Infinity] loop
         V := J.Johnson_Transition (Value, 0.0);
         Bad (V.Success, V.Fault, "yield_stress", "must be finite");
         V := J.Johnson_Stress (Value, 0.0, -1.0);
         Bad (V.Success, V.Fault, "yield_stress", "must be finite");
         V := J.Rankine_Stress (Value, 0.0, -1.0);
         Bad (V.Success, V.Fault, "yield_stress", "must be finite");
      end loop;
      V := J.Johnson_Transition (250.0, 0.0);
      Bad (V.Success, V.Fault, "e", "must be finite and greater than 0");
      V := J.Johnson_Stress (250.0, 0.0, -1.0);
      Bad (V.Success, V.Fault, "e", "must be finite and greater than 0");
      V := J.Rankine_Stress (250.0, 0.0, -1.0);
      Bad (V.Success, V.Fault, "e", "must be finite and greater than 0");
      V := J.Rankine_Stress (250.0, 2.0E5, -1.0);
      Bad (V.Success, V.Fault, "slenderness",
           "must be finite and not negative");
   end Input_Order;

   --  Given large valid inputs, arithmetic faults stay result values.
   procedure Extremes is
      R : J.Result := J.Johnson_Transition (Real'Last, Real'Last);
      S : L.Result;
   begin
      Assert (R.Success and then abs (R.Value - H.Pi * Math.Sqrt (2.0))
              <= 8.0 * Real'Model_Epsilon * R.Value, "transition fallback");
      R := J.Johnson_Stress (Real'Last, Real'Last, 0.0);
      Assert (not R.Success and then R.Fault.Kind = Not_Finite,
              "Johnson checks transition before choosing a branch");
      R := J.Tangent_Modulus (Real'Last, Real'Small, 2.0, Real'Last);
      Assert (not R.Success and then R.Fault.Kind = Not_Finite,
              "nonfinite tangent denominator");
      S := L.Ltb_Moment
        (Real'Last, 1.0, Real'Last, 1.0, 0.0, 1.0, 1.0, 1.0);
      Assert (not S.Success and then S.Fault.Kind = Not_Finite,
              "moment overflow");
      S := L.Ltb_Length (Real'Last, 1.0, Real'Last, 1.0, 0.0, 1.0);
      Assert (not S.Success and then S.Fault.Kind = Not_Finite,
              "length overflow");
   end Extremes;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Rows ("tests/fixtures/cases", "johnson_transition");
      Rows ("tests/fixtures/cases", "johnson_stress");
      Rows ("tests/fixtures/cases", "rankine_stress");
      Rows ("tests/fixtures/cases", "ltb_moment");
      Rows ("tests/fixtures/cases", "ltb_length");
      Rows ("tests/data/ltb_mono", "ltb_moment_monosymmetric");
      Rows ("tests/data/tangent_modulus", "tangent_modulus");
      Rows ("tests/data/tangent_modulus", "tangent_modulus_stress");
      Properties;
      Johnson_Properties;
      Ltb_Properties;
      Tangent_Properties;
      Input_Order;
      Extremes;
   end Run;
end Johnson_Tests;
