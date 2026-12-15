--  Shared numeric helpers of the plate and torsional packages.

generic
   type Real is digits <>;
package Ricemath_Stability.Solve with
    SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  sqrt (x^2 + y^2) without overflow of the squares (libm hypot role).
   function Hypot (X, Y : Real) return Real;

   --  Bisection of F on [Lo, Hi] with F (Lo) < 0 < F (Hi), as the Rust
   --  solver. Not_Converged marks a failed bracket, NaN or 2200 steps.
   function Bisect
     (F      : not null access function (X : Real) return Real;
      Lo, Hi : Real) return Result;
end Ricemath_Stability.Solve;
