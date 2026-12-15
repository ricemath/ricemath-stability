with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Secant
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Not_Negative : constant String := "must be finite and not negative";
   Positive_Msg : constant String := "must be finite and greater than 0";
   Euler_Msg    : constant String := "must be less than the Euler stress";

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Bad (Name, Reason : String) return Result
   is (False, Invalid (Name, Reason));

   --  Rust check_positive: finite first, then greater than zero.
   function Positive (Name : String; V : Real) return Result
   is (if not H.Is_Finite (V)
       then Bad (Name, "must be finite")
       elsif V > 0.0 then (True, 0.0)
       else Bad (Name, Positive_Msg));

   --  Rust check_nonnegative: finite first, then not negative.
   function Nonnegative (Name : String; V : Real) return Result
   is (if not H.Is_Finite (V)
       then Bad (Name, "must be finite")
       elsif V >= 0.0 then (True, 0.0)
       else Bad (Name, Not_Negative));

   function Ends (A, B : Real) return Result;
   function Hypot (A, B : Real) return Real;
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result;

   --  Rust check_ends: ecc_b not negative, ecc_a finite, |ecc_a| <= ecc_b.
   function Ends (A, B : Real) return Result is
      R : constant Result := Nonnegative ("ecc_b", B);
   begin
      if not R.Success then
         return R;
      elsif not H.Is_Finite (A) then
         return Bad ("ecc_a", "must be finite");
      elsif abs A > B then
         return Bad ("ecc_a", "absolute value must not exceed ecc_b");
      end if;
      return (True, 0.0);
   end Ends;

   --  sqrt (a*a + b*b) without overflow in the squares.
   function Hypot (A, B : Real) return Real is
      X : constant Real := abs A;
      Y : constant Real := abs B;
      M : constant Real := H.Max (X, Y);
   begin
      if M = 0.0 or else not H.Is_Finite (M) then
         return M;
      end if;
      return M * Math.Sqrt ((X / M) * (X / M) + (Y / M) * (Y / M));
   end Hypot;

   --  Rust bisection keeps the endpoint with smaller residual at adjacency.
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result
   is
      A     : Real := 0.0;
      B     : Real := Hi;
      FA    : constant Real := F (A);
      FB    : constant Real := F (B);
      FLow  : Real := FA;
      M, FM : Real;
   begin
      if FA = 0.0 then
         return Finite (A);
      elsif FB = 0.0 then
         return Finite (B);
      elsif not (FA < 0.0 and then FB > 0.0) then
         return (False, Not_Converged_Error (0));
      end if;
      declare
         FHigh : Real := FB;
      begin
         for Step in 0 .. 2199 loop
            M := A + (B - A) * 0.5;
            if M <= A or else M >= B then
               return Finite ((if abs FLow <= abs FHigh then A else B));
            end if;
            FM := F (M);
            if FM < 0.0 then
               A := M;
               FLow := FM;
            elsif FM > 0.0 then
               B := M;
               FHigh := FM;
            elsif FM = 0.0 then
               return Finite (M);
            else
               return
                 (False, Not_Converged_Error (Interfaces.Unsigned_32 (Step)));
            end if;
         end loop;
      end;
      return (False, Not_Converged_Error (2200));
   end Bisect;

   function Secant_Max_Stress
     (Sigma, E, Slenderness, Ecc : Real) return Result
   is
      R    : Result := Nonnegative ("sigma", Sigma);
      U, C : Real;
   begin
      if R.Success then
         R := Positive ("e", E);
      end if;
      if R.Success then
         R := Positive ("slenderness", Slenderness);
      end if;
      if R.Success then
         R := Nonnegative ("ecc", Ecc);
      end if;
      if not R.Success then
         return R;
      end if;
      U := Slenderness * 0.5 * Math.Sqrt (Sigma / E);
      C := Math.Cos (U);
      if U >= H.Frac_Pi_2 or else C <= 0.0 then
         return Bad ("sigma", Euler_Msg);
      end if;
      return Finite (Sigma * (1.0 + Ecc / C));
   end Secant_Max_Stress;

   function Secant_Yield_Stress
     (Yield_Stress, E, Slenderness, Ecc : Real) return Result
   is
      R             : Result := Positive ("yield_stress", Yield_Stress);
      Q, SE, Hi, Hw : Real;
      function G (S : Real) return Real;
      function G (S : Real) return Real is
      begin
         return
           (S - Yield_Stress) * Math.Cos (Hw * Math.Sqrt (S / E)) + S * Ecc;
      end G;
   begin
      if R.Success then
         R := Positive ("e", E);
      end if;
      if R.Success then
         R := Positive ("slenderness", Slenderness);
      end if;
      if R.Success then
         R := Positive ("ecc", Ecc);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / Slenderness;
      SE := Q * Q * E;
      Hi := H.Min (Yield_Stress, SE);
      Hw := Slenderness * 0.5;
      if G (Hi) <= 0.0 then
         return (True, Hi);
      end if;
      R := Bisect (G'Access, Hi);
      return (if R.Success then Finite (R.Value) else R);
   end Secant_Yield_Stress;

   function Secant_Max_Stress_Unequal
     (Sigma, E, Slenderness, Ecc_A, Ecc_B : Real) return Result
   is
      R                   : Result := Nonnegative ("sigma", Sigma);
      U, C, Sn, Beta, Amp : Real;
   begin
      if R.Success then
         R := Positive ("e", E);
      end if;
      if R.Success then
         R := Positive ("slenderness", Slenderness);
      end if;
      if R.Success then
         R := Ends (Ecc_A, Ecc_B);
      end if;
      if not R.Success then
         return R;
      elsif Ecc_A = Ecc_B then
         return Secant_Max_Stress (Sigma, E, Slenderness, Ecc_B);
      end if;
      U := Slenderness * 0.5 * Math.Sqrt (Sigma / E);
      C := Math.Cos (U);
      if U >= H.Frac_Pi_2 or else C <= 0.0 then
         return Bad ("sigma", Euler_Msg);
      end if;
      Sn := Math.Sin (U);
      Beta := Ecc_A / Ecc_B;
      if Beta > C * C - Sn * Sn then
         --  Hypot avoids cancellation in the radicand near beta = -1.
         Amp := Hypot ((1.0 + Beta) * Sn, (1.0 - Beta) * C) / (2.0 * Sn * C);
      else
         Amp := 1.0;
      end if;
      return Finite (Sigma * (1.0 + Ecc_B * Amp));
   end Secant_Max_Stress_Unequal;

   function Secant_Yield_Stress_Unequal
     (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B : Real) return Result
   is
      R           : Result := Positive ("yield_stress", Yield_Stress);
      Q, Hi, Beta : Real;
      function G (S : Real) return Real;
      function G (S : Real) return Real is
         U  : constant Real := Slenderness * 0.5 * Math.Sqrt (S / E);
         Sn : constant Real := Math.Sin (U);
         C  : constant Real := Math.Cos (U);
      begin
         if Beta > C * C - Sn * Sn then
            return
              (S - Yield_Stress) * (2.0 * Sn * C)
              + S * Ecc_B * Hypot ((1.0 + Beta) * Sn, (1.0 - Beta) * C);
         else
            return (S - Yield_Stress) + S * Ecc_B;
         end if;
      end G;
   begin
      if R.Success then
         R := Positive ("e", E);
      end if;
      if R.Success then
         R := Positive ("slenderness", Slenderness);
      end if;
      if R.Success then
         R := Ends (Ecc_A, Ecc_B);
      end if;
      if not R.Success then
         return R;
      elsif Ecc_A = Ecc_B and then Ecc_B > 0.0 then
         return Secant_Yield_Stress (Yield_Stress, E, Slenderness, Ecc_B);
      end if;
      Q := H.Pi / Slenderness;
      Hi := H.Min (Yield_Stress, Q * Q * E);
      if Ecc_B = 0.0 or else Ecc_A = -Ecc_B then
         return Finite (H.Min (Hi, Yield_Stress / (1.0 + Ecc_B)));
      end if;
      Beta := Ecc_A / Ecc_B;
      if G (Hi) <= 0.0 then
         return Finite (Hi);
      end if;
      R := Bisect (G'Access, Hi);
      return (if R.Success then Finite (R.Value) else R);
   end Secant_Yield_Stress_Unequal;
end Ricemath_Stability.Secant;
