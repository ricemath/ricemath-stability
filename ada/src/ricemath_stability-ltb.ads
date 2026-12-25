--  Elastic lateral-torsional buckling of a doubly symmetric beam.

with Ricemath_Stability.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Stability.Ltb with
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
   --  (pi/(k l)) sqrt(E Iy (G J + pi^2 E Cw/(kw l)^2)), force times length.
   --  E, G are stresses; Iy, J length^4; Cw length^6 (zero allowed); L length;
   --  K, Kw dimensionless. Invalid_Input names the first invalid input;
   --  Not_Finite marks overflow.
   function Ltb_Moment (E, G, Iy, J, Cw, L, K, Kw : Real) return Result;
   --  (pi/m) sqrt(E Iy) sqrt((G J + d)/2), d = hypot(G J, 2 m sqrt(Cw/Iy)).
   --  The span for k = kw = 1, in length units; M is force times length.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Ltb_Length (E, G, Iy, J, Cw, M : Real) return Result;
   --  py (a + sqrt(a^2 + c)), a = beta_x/2, c = Cw/Iy + G J/py,
   --  py = pi^2 E Iy/L^2; for a < 0, py c/(sqrt(a^2 + c) - a).
   --  Force times length. Beta_X is finite, in length units.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Ltb_Moment_Monosymmetric
     (E, G, Iy, J, Cw, Beta_X, L : Real) return Result;
   --  Uncertain calls: one Measured number for each input, in the order of
   --  the plain function; Corr is the correlation matrix (identity when
   --  absent). The value has the bits of the plain result. The Note is
   --  near_limit when nominal -/+ 2 std_dev leaves the range of an input
   --  (Cw may be 0; Beta_X has no limit). A bad std_dev raises
   --  U.Invalid_Input.
   function Ltb_Moment
     (E, G, Iy, J, Cw, L, K, Kw : U.Measured) return U.Output;
   function Ltb_Moment
     (E, G, Iy, J, Cw, L, K, Kw : U.Measured; Corr : U.Matrix)
      return U.Output;
   function Ltb_Length (E, G, Iy, J, Cw, M : U.Measured) return U.Output;
   function Ltb_Length
     (E, G, Iy, J, Cw, M : U.Measured; Corr : U.Matrix) return U.Output;
   function Ltb_Moment_Monosymmetric
     (E, G, Iy, J, Cw, Beta_X, L : U.Measured) return U.Output;
   function Ltb_Moment_Monosymmetric
     (E, G, Iy, J, Cw, Beta_X, L : U.Measured; Corr : U.Matrix)
      return U.Output;
end Ricemath_Stability.Ltb;
