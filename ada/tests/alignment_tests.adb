with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Alignment;

package body Alignment_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   package A is new Ricemath_Stability.Alignment (Real);
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Runner is new Replay.For_Real (Real);
   use Ricemath_Stability;
   use type A.Values;
   Suffix  : constant String :=
     (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   --  Rust uses 1e-9 for f64 round trips. For f32 use 16 eps relative.
   Tol     : constant Real :=
     (if Real'Machine_Mantissa = 24 then 16.0 * Real'Epsilon else 1.0E-9);
   type Numbers is array (Positive range <>) of Real;
   type Call is access function (X, Y : Real) return A.Result;
   type Calls is array (Positive range <>) of Call;
   Forward : constant Calls := [A.K_Braced'Access, A.K_Sway'Access];
   Inverse : constant Calls :=
     [A.G_For_K_Braced'Access, A.G_For_K_Sway'Access];

   function Evaluate (R : Fixture_Reader.Row) return Runner.Result is
      X    : constant Real := Real (R.Args (1));
      Y    : constant Real := Real (R.Args (2));
      Name : constant String := Fixture_Reader.Name_Of (R);
      V    : A.Result;
      Pair : A.Pair_Result;
   begin
      if Name = "stability_functions" then
         Pair := A.Stability_Functions (X);
         return
           (if Pair.Success
            then
              (True,
               2,
               [1 => Pair.Value (1), 2 => Pair.Value (2), others => 0.0])
            else (False, 0, Pair.Fault));
      elsif Name = "k_braced" then
         V := A.K_Braced (X, Y);
      elsif Name = "k_sway" then
         V := A.K_Sway (X, Y);
      elsif Name = "g_for_k_braced" then
         V := A.G_For_K_Braced (X, Y);
      else
         V := A.G_For_K_Sway (X, Y);
      end if;
      return
        (if V.Success
         then (True, 1, [1 => V.Value, others => 0.0])
         else (False, 0, V.Fault));
   end Evaluate;

   --  Given every fixture row, when replayed, then O, X and errors pass.
   procedure Rows (Path, Name : String; Count, Errors : Natural) is
      Table  : constant Fixture_Reader.Table :=
        Fixture_Reader.Read_File (Path & Suffix);
      Report : constant Runner.Report :=
        Runner.Run (Table, Name, "-", Evaluate'Access);
   begin
      Assert (Table.Ok, Path & ": " & Fixture_Reader.Reason_Of (Table));
      Assert (Report.Rows = Count, Name & " row count");
      Assert (Report.Error_Rows = Errors, Name & " error count");
      Assert
        (Report.Failures = 0,
         Name & " first failing row" & Natural'Image (Report.First_Failure));
   end Rows;

   function Value (R : A.Result) return Real is
   begin
      Assert
        (R.Success,
         "expected successful scalar result: "
         & (if R.Success then "ok" else Display (R.Fault)));
      return R.Value;
   end Value;

   procedure Bad (R : A.Result; Name, Reason : String) is
   begin
      Assert
        (not R.Success
         and then R.Fault.Kind = Invalid_Input
         and then Display (R.Fault) = "invalid input " & Name & ": " & Reason,
         "input " & Name);
   end Bad;

   --  Given invalid inputs, when called, then the first input and text agree.
   procedure Inputs is
      Pos        : constant String := "must be finite and greater than 0";
      Braced     : constant String := "must be finite and in (1/2, 1)";
      Sway       : constant String := "must be finite and greater than 1";
      Impossible : constant String := "no positive end restraint gives this K";
      Bads       : constant Numbers :=
        [0.0, -2.0, H.Nan, H.Infinity, -H.Infinity];
      R          : A.Result;
      Pair       : A.Pair_Result;
   begin
      for F of Forward loop
         for B of Bads loop
            declare
               Why : constant String :=
                 (if H.Is_Finite (B) then Pos else "must be finite");
            begin
               Bad (F (B, 1.0), "ga", Why);
               Bad (F (1.0, B), "gb", Why);
            end;
         end loop;
         Bad (F (0.0, H.Nan), "ga", Pos);
         R := F (Real'Last, Real'Last);
         Assert
           (not R.Success and then R.Fault.Kind = Not_Converged,
            "overflow bracket");
      end loop;
      for B of Numbers'[0.0, 0.5, 1.0, H.Nan, H.Infinity] loop
         Bad (A.G_For_K_Braced (B, 0.0), "k", Braced);
         Bad (A.G_For_K_Sway (B, 0.0), "k", Sway);
      end loop;
      Bad (A.G_For_K_Braced (2.0, 1.0), "k", Braced);
      for B of Bads loop
         declare
            Why : constant String :=
              (if H.Is_Finite (B) then Pos else "must be finite");
         begin
            Bad (A.G_For_K_Braced (0.75, B), "gb", Why);
            Bad (A.G_For_K_Sway (2.0, B), "gb", Why);
         end;
      end loop;
      Bad (A.G_For_K_Braced (0.6, 1.0), "k", Impossible);
      Bad (A.G_For_K_Sway (1.1, 100.0), "k", Impossible);
      for P of Numbers'[-1.0, 4.0, H.Nan, H.Infinity, -H.Infinity] loop
         Pair := A.Stability_Functions (P);
         Assert
           (not Pair.Success
            and then Display (Pair.Fault)
                     = "invalid input p: must be finite and in [0, 4)",
            "p domain");
      end loop;
   end Inputs;

   --  Given swapped ends and increasing G, then symmetry and monotony hold.
   procedure Properties is
      Left, Right, Previous, K : Real;
      Last                     : Real := H.Infinity;
      Pair                     : A.Pair_Result;
      --  Rust limits are f64-only. f32 uses the fixture range and 1e-5.
      Small                    : constant Real :=
        (if Real'Machine_Mantissa = 24 then 1.0E-6 else 1.0E-9);
      Large                    : constant Real :=
        (if Real'Machine_Mantissa = 24 then 1.0E6 else 1.0E9);
      Bound                    : constant Real :=
        (if Real'Machine_Mantissa = 24 then 1.0E-5 else 1.0E-6);
   begin
      for F of Forward loop
         for G of Numbers'[0.3, 1.0] loop
            Left := Value (F (G, 4.0));
            Right := Value (F (4.0, G));
            Assert (abs (Left - Right) <= 4.0 * Real'Epsilon, "symmetry");
         end loop;
         Left := Value (F (1.0, 9.0));
         Right := Value (F (9.0, 1.0));
         Assert (abs (Left - Right) <= 4.0 * Real'Epsilon, "symmetry 1,9");
         Previous := Value (F (0.1, 0.1));
         for G of Numbers'[0.5, 1.0, 2.0, 5.0, 10.0] loop
            K := Value (F (G, G));
            Assert (K > Previous, "factor rises");
            Previous := K;
         end loop;
      end loop;
      Assert
        (abs (Value (A.K_Braced (Small, Small)) - 0.5) <= Bound,
         "braced fixed limit");
      Assert
        (abs (Value (A.K_Braced (Large, Large)) - 1.0) <= Bound,
         "braced pinned limit");
      Assert
        (abs (Value (A.K_Sway (Small, Small)) - 1.0) <= Bound,
         "sway fixed limit");
      Assert
        (abs (Value (A.K_Sway (Small, Large)) - 2.0) <= 1.0E-3,
         "sway split limit");
      Pair := A.Stability_Functions (0.0);
      Assert
        (Pair.Success and then Pair.Value = A.Values'[4.0, 2.0], "zero load");
      for I in 0 .. 19 loop
         Pair := A.Stability_Functions (Real (I) * Real (Long_Float'(0.19)));
         Assert (Pair.Success and then Pair.Value (1) < Last, "s decreases");
         Last := Pair.Value (1);
      end loop;
   end Properties;

   --  Given feasible target K, when inverted and evaluated, then K returns.
   procedure Round_Trips is
      Ks    : constant array (1 .. 2) of Numbers (1 .. 4) :=
        [[0.6, 0.7, 0.8, 0.9], [1.1, 1.3, 2.0, 2.5]];
      Gs    : constant array (1 .. 2) of Numbers (1 .. 4) :=
        [[0.1, 2.0, 5.0, 10.0], [0.1, 1.0, 5.0, 10.0]];
      Ga, K : Real;
   begin
      for I in 1 .. 2 loop
         for J in 1 .. 4 loop
            Ga := Value (Inverse (I) (Ks (I) (J), Gs (I) (J)));
            K := Value (Forward (I) (Ga, Gs (I) (J)));
            Assert (abs (K - Ks (I) (J)) < Tol * Ks (I) (J), "round trip");
         end loop;
      end loop;
   end Round_Trips;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Rows ("tests/fixtures/cases", "k_braced", 40, 4);
      Rows ("tests/fixtures/cases", "k_sway", 40, 4);
      Rows ("tests/data/alignment_inverse", "g_for_k_braced", 9, 5);
      Rows ("tests/data/alignment_inverse", "g_for_k_sway", 9, 4);
      Rows ("tests/data/alignment_inverse", "stability_functions", 15, 3);
      Inputs;
      Properties;
      Round_Trips;
   end Run;
end Alignment_Tests;
