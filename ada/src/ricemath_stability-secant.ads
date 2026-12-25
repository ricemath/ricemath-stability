--  Secant formula of an eccentrically loaded pinned column, and its inverse.

with Ricemath_Stability.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Stability.Secant with
    SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package U is new Ricemath_Stability.Uncertain (Real);
   --  A value, or the error that the Rust function returns.
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  sigma (1 + ecc / cos(u)), u = slenderness / 2 * sqrt(sigma / e).
   --  Sigma and E are stresses; Slenderness and Ecc have no unit.
   --  Invalid_Input names the first bad input, or "sigma" at the Euler
   --  stress. Not_Finite marks overflow.
   function Secant_Max_Stress
     (Sigma, E, Slenderness, Ecc : Real) return Result;

   --  Root of sigma (1 + ecc sec(u)) = yield_stress below the Euler stress.
   --  Yield_Stress and E are stresses; Slenderness and Ecc have no unit.
   --  Invalid_Input names the first bad input. Not_Converged marks a failed
   --  bracket or search. Not_Finite marks a result that is not finite.
   function Secant_Yield_Stress
     (Yield_Stress, E, Slenderness, Ecc : Real) return Result;

   --  Largest stress for end eccentricities Ecc_A and Ecc_B, |Ecc_A| <= Ecc_B.
   --  A negative Ecc_A gives double curvature. Units as Secant_Max_Stress.
   --  Invalid_Input names the first bad input. Not_Finite marks overflow.
   function Secant_Max_Stress_Unequal
     (Sigma, E, Slenderness, Ecc_A, Ecc_B : Real) return Result;

   --  Average stress at first yield for unequal end eccentricities.
   --  Result is in [0, min(yield_stress, Euler stress)].
   --  Invalid_Input names the first bad input. Not_Converged marks a failed
   --  search. Not_Finite marks a result that is not finite.
   function Secant_Yield_Stress_Unequal
     (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B : Real) return Result;
   --  Uncertain calls: one Measured number for each input, in the order of
   --  the plain function; Corr is the correlation matrix (identity when
   --  absent). The value has the bits of the plain result. The Note is
   --  near_limit when nominal -/+ 2 std_dev reaches a limit of an input.
   --  A bad std_dev or a nominal value that the plain call refuses raises
   --  U.Invalid_Input. A root with no finite slope gives an unavailable note.
   function Secant_Max_Stress
     (Sigma, E, Slenderness, Ecc : U.Measured) return U.Output;
   function Secant_Max_Stress
     (Sigma, E, Slenderness, Ecc : U.Measured; Corr : U.Matrix)
      return U.Output;
   function Secant_Yield_Stress
     (Yield_Stress, E, Slenderness, Ecc : U.Measured) return U.Output;
   function Secant_Yield_Stress
     (Yield_Stress, E, Slenderness, Ecc : U.Measured; Corr : U.Matrix)
      return U.Output;
   function Secant_Max_Stress_Unequal
     (Sigma, E, Slenderness, Ecc_A, Ecc_B : U.Measured) return U.Output;
   function Secant_Max_Stress_Unequal
     (Sigma, E, Slenderness, Ecc_A, Ecc_B : U.Measured; Corr : U.Matrix)
      return U.Output;
   function Secant_Yield_Stress_Unequal
     (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B : U.Measured) return U.Output;
   function Secant_Yield_Stress_Unequal
     (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B : U.Measured; Corr : U.Matrix)
      return U.Output;
end Ricemath_Stability.Secant;
