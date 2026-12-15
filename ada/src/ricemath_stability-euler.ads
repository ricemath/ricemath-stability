--  Elastic column buckling in consistent units. Arithmetic uses Real.

generic
   type Real is digits <>;
package Ricemath_Stability.Euler with
    SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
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
   --  Invalid_Input names the first nonfinite or nonpositive input.
   --  Not_Finite means that the load cannot be represented.
   function Euler_Load (E, I, L_Eff : Real) return Result;

   --  pi^2 E / slenderness^2, in stress units. Slenderness is dimensionless.
   --  Invalid_Input names the first nonfinite or nonpositive input.
   --  Not_Finite means that the stress cannot be represented.
   function Euler_Stress (E, Slenderness : Real) return Result;

   --  pi * (sqrt(E) / sqrt(stress)), dimensionless. Both inputs are stresses.
   --  Invalid_Input names the first nonfinite or nonpositive input.
   --  Not_Finite means that the slenderness cannot be represented.
   function Euler_Slenderness (E, Stress : Real) return Result;

   --  Minimize pi^2 E I m^2/L^2 + k_f L^2/(m^2 pi^2) over integer m >= 1.
   --  Value is force, Waves is m, Length is 2. k_f is force/length^2.
   --  Invalid_Input names the first invalid input: E, I, L must be positive;
   --  k_f may be zero. All must be finite. Not_Finite marks load overflow.
   --  A tie selects the smaller m. Zero support gives the Euler load.
   function Euler_Load_Foundation (E, I, L, K_F : Real) return Result;

   --  First root of n1 cos(a) cos(b) - n2 r sin(a) sin(b) = 0,
   --  a = sqrt(value*n1/(E*i1))*l1, b = sqrt(value*n2/(E*i2))*l2,
   --  r = sqrt(n1*i2/(n2*i1)). Segment 1 starts at the fixed base.
   --  Value is dimensionless; E is stress, i1 and i2 are length^4,
   --  l1 and l2 are lengths, n1 and n2 are forces in consistent units.
   --  Invalid_Input names the first nonfinite or nonpositive input.
   --  Not_Finite marks an unrepresentable bound, ratio, or result.
   --  Not_Converged marks a failed bracket or search, with its step count.
   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : Real) return Result;
end Ricemath_Stability.Euler;
