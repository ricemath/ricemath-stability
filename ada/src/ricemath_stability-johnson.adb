with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Johnson
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Coefficient_64 : constant Long_Float := 0.002;
   Coefficient    : constant Real := Real (Coefficient_64);

   --  Keep IEEE intermediates out of the elementary function contracts.
   function Sqrt (Value : Real) return Real
   is (if H.Is_Finite (Value) then Math.Sqrt (Value) else Value);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Power (Base, Exponent : Real) return Real;
   function Curve (E, Sigma_02, N : Real) return Result;
   function Stress_Inputs (Yield_Stress, E, Slenderness : Real) return Result;
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result;

   --  Rust check_positive / check_nonnegative: finite first, then sign.
   function Check
     (Name : String; Value : Real; Zero_Ok : Boolean) return Result
   is (if not H.Is_Finite (Value)
       then (False, Invalid (Name, "must be finite"))
       elsif Value < 0.0 or else (Value = 0.0 and then not Zero_Ok)
       then
         (False,
          Invalid
            (Name,
             (if Zero_Ok
              then "must be finite and not negative"
              else "must be finite and greater than 0")))
       else (True, Value));

   --  Rust libm pow in binary64, then rounded to Real.
   function Power (Base, Exponent : Real) return Real is
   begin
      return Real (Math64."**" (Long_Float (Base), Long_Float (Exponent)));
   exception
      when Constraint_Error =>
         return H.Infinity;
   end Power;

   function Curve (E, Sigma_02, N : Real) return Result is
      R : Result := Check ("e", E, False);
   begin
      if R.Success then
         R := Check ("sigma_02", Sigma_02, False);
      end if;
      if R.Success and then not H.Is_Finite (N) then
         return (False, Invalid ("n", "must be finite"));
      elsif R.Success and then N <= 1.0 then
         return (False, Invalid ("n", "must be finite and greater than 1"));
      end if;
      return R;
   end Curve;

   function Johnson_Transition (Yield_Stress, E : Real) return Result is
      R      : Result := Check ("yield_stress", Yield_Stress, False);
      Direct : Real;
   begin
      if R.Success then
         R := Check ("e", E, False);
      end if;
      if not R.Success then
         return R;
      end if;
      Direct := H.Pi * Sqrt (2.0 * E) / Sqrt (Yield_Stress);
      if H.Is_Finite (Direct) then
         return Finite (Direct);
      end if;
      --  2 * E or the numerator overflowed: divide the square roots first.
      return
        Finite
          (H.Pi
           * Sqrt (2.0)
           * (Sqrt (E) / Sqrt (Yield_Stress)));
   end Johnson_Transition;

   function Stress_Inputs (Yield_Stress, E, Slenderness : Real) return Result
   is
      R : Result := Check ("yield_stress", Yield_Stress, False);
   begin
      if R.Success then
         R := Check ("e", E, False);
      end if;
      if R.Success then
         R := Check ("slenderness", Slenderness, True);
      end if;
      return R;
   end Stress_Inputs;

   function Johnson_Stress (Yield_Stress, E, Slenderness : Real) return Result
   is
      R    : constant Result := Stress_Inputs (Yield_Stress, E, Slenderness);
      Lt   : Result;
      T, Q : Real;
   begin
      if not R.Success then
         return R;
      end if;
      Lt := Finite (H.Pi * Sqrt (2.0 * E) / Sqrt (Yield_Stress));
      if not Lt.Success then
         return Lt;
      elsif Slenderness <= Lt.Value then
         T := Slenderness / Lt.Value;
         return Finite (Yield_Stress * (1.0 - 0.5 * T * T));
      end if;
      Q := H.Pi / Slenderness;
      return Finite (Q * Q * E);
   end Johnson_Stress;

   function Rankine_Stress (Yield_Stress, E, Slenderness : Real) return Result
   is
      R : constant Result := Stress_Inputs (Yield_Stress, E, Slenderness);
      Q : Real;
   begin
      if not R.Success then
         return R;
      end if;
      Q := Slenderness / H.Pi;
      return Finite (Yield_Stress / (1.0 + Yield_Stress / E * Q * Q));
   end Rankine_Stress;

   function Tangent_Modulus (E, Sigma_02, N, Sigma : Real) return Result is
      R : Result := Curve (E, Sigma_02, N);
      A : Real;
      D : Result;
   begin
      if R.Success then
         R := Check ("sigma", Sigma, True);
      end if;
      if not R.Success then
         return R;
      elsif Sigma = 0.0 then
         return (True, E);
      end if;
      A := Coefficient * N;
      D :=
        Finite (1.0 + A * (E / Sigma_02) * Power (Sigma / Sigma_02, N - 1.0));
      return (if D.Success then Finite (E / D.Value) else D);
   end Tangent_Modulus;

   --  Rust bisection keeps the endpoint with smaller residual at adjacency.
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result
   is
      A     : constant Real := 0.0;
      Lo    : Real := A;
      B     : Real := Hi;
      FA    : Real := F (Lo);
      FB    : Real := F (B);
      M, FM : Real;
   begin
      if FA = 0.0 then
         return Finite (Lo);
      elsif FB = 0.0 then
         return Finite (B);
      elsif not (FA < 0.0 and then FB > 0.0) then
         return (False, Not_Converged_Error (0));
      end if;
      for Step in 0 .. 2199 loop
         M := Lo + (B - Lo) * 0.5;
         if M <= Lo or else M >= B then
            return Finite ((if abs FA <= abs FB then Lo else B));
         end if;
         FM := F (M);
         if FM < 0.0 then
            Lo := M;
            FA := FM;
         elsif FM > 0.0 then
            B := M;
            FB := FM;
         elsif FM = 0.0 then
            return Finite (M);
         else
            return
              (False, Not_Converged_Error (Interfaces.Unsigned_32 (Step)));
         end if;
      end loop;
      return (False, Not_Converged_Error (2200));
   end Bisect;

   function Tangent_Modulus_Stress
     (E, Sigma_02, N, Slenderness : Real) return Result
   is
      R      : Result := Curve (E, Sigma_02, N);
      A, Q   : Real;
      Target : Result;
      Hi     : Result;
      function Residual (Sigma : Real) return Real
      is (Sigma / E + A * Power (Sigma / Sigma_02, N) - Target.Value);
   begin
      if R.Success then
         R := Check ("slenderness", Slenderness, False);
      end if;
      if not R.Success then
         return R;
      end if;
      A := Coefficient * N;
      Q := H.Pi / Slenderness;
      Target := Finite (Q * Q);
      if not Target.Success then
         return Target;
      end if;
      Hi :=
        Finite
          (H.Min
             (Target.Value * E, Sigma_02 * Power (Target.Value / A, 1.0 / N)));
      return (if Hi.Success then Bisect (Residual'Access, Hi.Value) else Hi);
   end Tangent_Modulus_Stress;
end Ricemath_Stability.Johnson;
