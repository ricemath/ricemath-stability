with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Ltb
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   type Mode is (Positive_Only, Not_Negative, Any_Finite);

   --  Keep IEEE intermediates out of the elementary function contracts.
   function Sqrt (Value : Real) return Real
   is (if H.Is_Finite (Value) then Math.Sqrt (Value) else Value);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Section (E, G, Iy, J, Cw : Real) return Result;
   function Hypot (X, Y : Real) return Real;

   --  Rust check_positive, check_nonnegative and check_finite.
   function Check (Name : String; Value : Real; M : Mode) return Result
   is (if not H.Is_Finite (Value)
       then (False, Invalid (Name, "must be finite"))
       elsif M = Positive_Only and then Value <= 0.0
       then (False, Invalid (Name, "must be finite and greater than 0"))
       elsif M = Not_Negative and then Value < 0.0
       then (False, Invalid (Name, "must be finite and not negative"))
       else (True, Value));

   --  The four section inputs and Cw, in argument order.
   function Section (E, G, Iy, J, Cw : Real) return Result is
      R : Result := Check ("e", E, Positive_Only);
   begin
      if R.Success then
         R := Check ("g", G, Positive_Only);
      end if;
      if R.Success then
         R := Check ("iy", Iy, Positive_Only);
      end if;
      if R.Success then
         R := Check ("j", J, Positive_Only);
      end if;
      if R.Success then
         R := Check ("cw", Cw, Not_Negative);
      end if;
      return R;
   end Section;

   --  sqrt (x^2 + y^2) without overflow of the squares (libm hypot role).
   function Hypot (X, Y : Real) return Real is
      Big   : constant Real := H.Max (abs X, abs Y);
      Small : constant Real := H.Min (abs X, abs Y);
      Ratio : Real;
   begin
      if not H.Is_Finite (Big) or else Big = 0.0 then
         return Big;
      end if;
      Ratio := Small / Big;
      return Big * Sqrt (1.0 + Ratio * Ratio);
   end Hypot;

   function Ltb_Moment (E, G, Iy, J, Cw, L, K, Kw : Real) return Result is
      R     : Result := Section (E, G, Iy, J, Cw);
      Q, Qw : Real;
   begin
      if R.Success then
         R := Check ("l", L, Positive_Only);
      end if;
      if R.Success then
         R := Check ("k", K, Positive_Only);
      end if;
      if R.Success then
         R := Check ("kw", Kw, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / (K * L);
      Qw := H.Pi / (Kw * L);
      return
        Finite (Q * Sqrt (E * Iy) * Sqrt (G * J + Qw * Qw * E * Cw));
   end Ltb_Moment;

   function Ltb_Length (E, G, Iy, J, Cw, M : Real) return Result is
      R     : Result := Section (E, G, Iy, J, Cw);
      Gj, D : Real;
   begin
      if R.Success then
         R := Check ("m", M, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Gj := G * J;
      D := Hypot (Gj, 2.0 * M * Sqrt (Cw / Iy));
      return
        Finite (H.Pi / M * Sqrt (E * Iy) * Sqrt ((Gj + D) * 0.5));
   end Ltb_Length;

   function Ltb_Moment_Monosymmetric
     (E, G, Iy, J, Cw, Beta_X, L : Real) return Result
   is
      R                         : Result := Section (E, G, Iy, J, Cw);
      Q, Py, A, C, Root, Factor : Real;
   begin
      if R.Success then
         R := Check ("beta_x", Beta_X, Any_Finite);
      end if;
      if R.Success then
         R := Check ("l", L, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / L;
      Py := Q * Q * E * Iy;
      A := Beta_X * 0.5;
      C := Cw / Iy + G * J / Py;
      Root := Sqrt (A * A + C);
      Factor := (if A >= 0.0 then A + Root else C / (Root - A));
      return Finite (Py * Factor);
   end Ltb_Moment_Monosymmetric;
end Ricemath_Stability.Ltb;
