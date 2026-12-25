--  Elastic column buckling in consistent units. Arithmetic uses Real.

with Ricemath_Stability.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Stability.Euler with
    SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package U is new Ricemath_Stability.Uncertain (Real);
   --  Positive inputs must be finite and greater than zero.
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value  : Real;
            Waves  : Real := 1.0;
            Length : Positive range 1 .. 2 := 1;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  pi^2 E I / L_eff^2, in force units. E is stress, I is length^4.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Euler_Load (E, I, L_Eff : Real) return Result;
   --  pi^2 E / slenderness^2, in stress units. Slenderness is dimensionless.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Euler_Stress (E, Slenderness : Real) return Result;
   --  pi * (sqrt(E) / sqrt(stress)), dimensionless. Both inputs are stresses.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   function Euler_Slenderness (E, Stress : Real) return Result;
   --  Minimize pi^2 E I m^2/L^2 + k_f L^2/(m^2 pi^2) over integer m >= 1.
   --  Value is force, Waves is m, Length is 2; k_f is force/length^2.
   --  E, I, L must be positive; k_f may be zero. All must be finite.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   --  Ties select smaller m. Zero support gives Euler load.
   function Euler_Load_Foundation (E, I, L, K_F : Real) return Result;
   --  First root of n1 cos(a) cos(b) - n2 r sin(a) sin(b) = 0,
   --  a = sqrt(value*n1/(E*i1))*l1, b = sqrt(value*n2/(E*i2))*l2,
   --  r = sqrt(n1*i2/(n2*i1)). Segment 1 starts at the fixed base.
   --  Value is dimensionless; E is stress, I length^4, L length, N force.
   --  Invalid_Input names the first invalid input; Not_Finite marks overflow.
   --  Not_Converged marks a failed bracket or search, with its step count.
   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : Real) return Result;
   --  Uncertain calls: one Measured number for each input, in the order of
   --  the plain function. The value has the bits of the plain result. The
   --  Note is near_limit when nominal -/+ 2 std_dev leaves the range of an
   --  input. A bad std_dev or a nominal value outside its range raises
   --  U.Invalid_Input. Corr is the correlation matrix (identity when absent).
   function Euler_Load (E, I, L_Eff : U.Measured) return U.Output;
   function Euler_Load
     (E, I, L_Eff : U.Measured; Corr : U.Matrix) return U.Output;
   function Euler_Stress (E, Slenderness : U.Measured) return U.Output;
   function Euler_Stress
     (E, Slenderness : U.Measured; Corr : U.Matrix) return U.Output;
   function Euler_Slenderness (E, Stress : U.Measured) return U.Output;
   function Euler_Slenderness
     (E, Stress : U.Measured; Corr : U.Matrix) return U.Output;

   --  Uncertain critical load and half-wave number of Euler_Load_Foundation,
   --  inputs in the order E, I, L, K_F. Each output stands alone: near a mode
   --  crossing the load keeps a std_dev with a near_limit note and the mode
   --  is unavailable (its read raises U.Unavailable_Output). An exact point
   --  on a crossing makes both unavailable. Raises U.Invalid_Input for a bad
   --  std_dev or a nominal value that the plain call refuses.
   type Foundation_Output is record
      Load : U.Output (4);
      Mode : U.Output (4);
   end record;
   function Euler_Load_Foundation
     (E, I, L, K_F : U.Measured) return Foundation_Output;

   --  Uncertain stepped-column factor, inputs in the order of the plain
   --  function. Raises U.Invalid_Input as the calls above.
   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : U.Measured) return U.Output;
   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : U.Measured; Corr : U.Matrix)
      return U.Output;
   function Euler_Load_Foundation
     (E, I, L, K_F : U.Measured; Corr : U.Matrix) return Foundation_Output;
end Ricemath_Stability.Euler;
