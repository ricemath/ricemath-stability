with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Solve;

package body Ricemath_Stability.Torsional
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package S is new Ricemath_Stability.Solve (Real);

   type Mode is (Positive_Only, Not_Negative, Any_Finite);

   function Sqrt (Value : Real) return Real
   is (if H.Is_Finite (Value) then Math.Sqrt (Value) else Value);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   --  Rust check_positive, check_nonnegative and check_finite.
   function Check (Name : String; Value : Real; M : Mode) return Result
   is (if not H.Is_Finite (Value)
       then (False, Invalid (Name, "must be finite"))
       elsif M = Positive_Only and then Value <= 0.0
       then (False, Invalid (Name, "must be finite and greater than 0"))
       elsif M = Not_Negative and then Value < 0.0
       then (False, Invalid (Name, "must be finite and not negative"))
       else (True, Value));

   function Torsional_Load (E, G, J, Cw, L_Z, R0 : Real) return Result is
      R : Result := Check ("e", E, Positive_Only);
      Q : Real;
   begin
      if R.Success then
         R := Check ("g", G, Positive_Only);
      end if;
      if R.Success then
         R := Check ("j", J, Positive_Only);
      end if;
      if R.Success then
         R := Check ("cw", Cw, Not_Negative);
      end if;
      if R.Success then
         R := Check ("l_z", L_Z, Positive_Only);
      end if;
      if R.Success then
         R := Check ("r0", R0, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / L_Z;
      return Finite ((G * J + Q * Q * E * Cw) / R0 / R0);
   end Torsional_Load;

   function Flexural_Torsional_Symmetric (Py, Pz, H : Real) return Result is
      R    : Result := Check ("py", Py, Positive_Only);
      D, W : Real;
   begin
      if R.Success then
         R := Check ("pz", Pz, Positive_Only);
      end if;
      if R.Success then
         R := Check ("h", H, Positive_Only);
      end if;
      if R.Success and then H > 1.0 then
         R := (False, Invalid ("h", "must be at most 1"));
      end if;
      if not R.Success then
         return R;
      end if;
      D := S.Hypot (Py - Pz, 2.0 * Sqrt (1.0 - H) * Sqrt (Py) * Sqrt (Pz));
      W := (Py + Pz) + D;
      return Finite (2.0 * (Py / W) * Pz);
   end Flexural_Torsional_Symmetric;

   function Flexural_Torsional_Load
     (Px, Py, Pz, X0, Y0, R0 : Real) return Result
   is
      R             : Result := Check ("px", Px, Positive_Only);
      M, Xr, Yr, Zr : Real;
      A, B          : Real;
      Root          : S.Result;

      function Cubic (T : Real) return Real
      is ((T - Xr)
          * (T - Yr)
          * (T - Zr)
          - T * T * (A * (T - Yr) + B * (T - Xr)));
   begin
      if R.Success then
         R := Check ("py", Py, Positive_Only);
      end if;
      if R.Success then
         R := Check ("pz", Pz, Positive_Only);
      end if;
      if R.Success then
         R := Check ("x0", X0, Any_Finite);
      end if;
      if R.Success then
         R := Check ("y0", Y0, Any_Finite);
      end if;
      if R.Success then
         R := Check ("r0", R0, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      M := H.Min (H.Min (Px, Py), Pz);
      Xr := Px / M;
      Yr := Py / M;
      Zr := Pz / M;
      A := (X0 / R0) * (X0 / R0);
      B := (Y0 / R0) * (Y0 / R0);
      if A + B >= 1.0 then
         return (False, Invalid ("r0", "must satisfy r0^2 > x0^2 + y0^2"));
      end if;
      Root := S.Bisect (Cubic'Access, 0.0, 1.0);
      if not Root.Success then
         return (False, Root.Fault);
      end if;
      return Finite (Root.Value * M);
   end Flexural_Torsional_Load;
end Ricemath_Stability.Torsional;
