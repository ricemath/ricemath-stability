--  Johnson parabola, Rankine-Gordon and Ramberg-Osgood tangent modulus.

with Ricemath_Stability.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Stability.Johnson with
    SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package U is new Ricemath_Stability.Uncertain (Real);
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  pi * sqrt(2 E) / sqrt(sy), dimensionless. Both inputs are stresses.
   --  Invalid_Input names yield_stress or e; Not_Finite marks overflow.
   function Johnson_Transition (Yield_Stress, E : Real) return Result;
   --  sy (1 - (l/lt)^2 / 2) up to lt, else pi^2 E / l^2, in stress units.
   --  Slenderness l is dimensionless and not negative.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Johnson_Stress (Yield_Stress, E, Slenderness : Real) return Result;
   --  sy / (1 + sy l^2 / (pi^2 E)), in stress units.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Rankine_Stress (Yield_Stress, E, Slenderness : Real) return Result;
   --  E / (1 + 0.002 n (E/s02) (s/s02)^(n-1)), in stress units; E at zero.
   --  E, s02 > 0, n > 1, sigma >= 0, all finite; n is dimensionless.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Tangent_Modulus (E, Sigma_02, N, Sigma : Real) return Result;
   --  Root of s/E + 0.002 n (s/s02)^n = (pi/l)^2, in stress units.
   --  E, s02 > 0, n > 1, l > 0; n and l are dimensionless, inputs finite.
   --  Invalid_Input names the first invalid input. Not_Finite for target or
   --  bound overflow;
   --  Not_Converged when the bisection fails.
   function Tangent_Modulus_Stress
     (E, Sigma_02, N, Slenderness : Real) return Result;
   --  Uncertain calls: one Measured number for each input, in the order of
   --  the plain function; Corr is the correlation matrix (identity when
   --  absent). The value has the bits of the plain result. The Note is
   --  near_limit when nominal -/+ 2 std_dev leaves the range of an input,
   --  and also at the seam of Johnson_Stress. Unavailable is the note of a
   --  jump at the seam or of an infinite slope; reading its value raises
   --  U.Unavailable_Output. A bad std_dev raises U.Invalid_Input.
   function Johnson_Transition (Yield_Stress, E : U.Measured) return U.Output;
   function Johnson_Transition
     (Yield_Stress, E : U.Measured; Corr : U.Matrix) return U.Output;
   function Johnson_Stress
     (Yield_Stress, E, Slenderness : U.Measured) return U.Output;
   function Johnson_Stress
     (Yield_Stress, E, Slenderness : U.Measured; Corr : U.Matrix)
      return U.Output;
   function Rankine_Stress
     (Yield_Stress, E, Slenderness : U.Measured) return U.Output;
   function Rankine_Stress
     (Yield_Stress, E, Slenderness : U.Measured; Corr : U.Matrix)
      return U.Output;
   function Tangent_Modulus (E, Sigma_02, N, Sigma : U.Measured)
      return U.Output;
   function Tangent_Modulus
     (E, Sigma_02, N, Sigma : U.Measured; Corr : U.Matrix) return U.Output;
   function Tangent_Modulus_Stress
     (E, Sigma_02, N, Slenderness : U.Measured) return U.Output;
   function Tangent_Modulus_Stress
     (E, Sigma_02, N, Slenderness : U.Measured; Corr : U.Matrix)
      return U.Output;
end Ricemath_Stability.Johnson;
