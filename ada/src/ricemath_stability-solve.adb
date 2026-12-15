with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Solve
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Hypot (X, Y : Real) return Real is
      Big   : constant Real := H.Max (abs X, abs Y);
      Small : constant Real := H.Min (abs X, abs Y);
      Ratio : Real;
   begin
      if not H.Is_Finite (Big) or else Big = 0.0 then
         return Big;
      end if;
      Ratio := Small / Big;
      return Big * Math.Sqrt (1.0 + Ratio * Ratio);
   end Hypot;

   --  Rust bisection keeps the endpoint with smaller residual at adjacency.
   function Bisect
     (F      : not null access function (X : Real) return Real;
      Lo, Hi : Real) return Result
   is
      A     : Real := Lo;
      B     : Real := Hi;
      FA    : Real := F (A);
      FB    : Real := F (B);
      M, FM : Real;
   begin
      if FA = 0.0 then
         return Finite (A);
      elsif FB = 0.0 then
         return Finite (B);
      elsif not (FA < 0.0 and then FB > 0.0) then
         return (False, Not_Converged_Error (0));
      end if;
      for Step in 0 .. 2199 loop
         M := A + (B - A) * 0.5;
         if M <= A or else M >= B then
            return Finite ((if abs FA <= abs FB then A else B));
         end if;
         FM := F (M);
         if FM < 0.0 then
            A := M;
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
end Ricemath_Stability.Solve;
