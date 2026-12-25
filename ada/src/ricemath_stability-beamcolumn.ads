--  Beam-column amplification factors. P is the load over the Euler load.

with Ricemath_Stability.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Stability.Beamcolumn with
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
   --  Moment factor of a pinned member, uniform load, u=pi/2*sqrt(p):
   --  (sin(u/2)/(u/2))^2/cos(u). Dimensionless. p in [0,1).
   --  Invalid_Input: p finite, then p<1. Not_Finite: nonfinite value.
   function Amplification_Uniform_Load (P : Real) return Result;
   --  Moment factor of a pinned member, midspan point load: tan(u)/u.
   --  Dimensionless. Errors as Amplification_Uniform_Load.
   function Amplification_Point_Load (P : Real) return Result;
   --  Moment factor for end moments, ratio beta in [-1,1], else 1:
   --  sqrt((1-b)^2+4*b*sin(u)^2)/(2*sin(u)*cos(u)) if b>cos(2u).
   --  Dimensionless. Invalid_Input: p, then beta (finite, in [-1,1]).
   function Amplification_End_Moments (P, Beta : Real) return Result;
   --  Fixed-end moment factor at the ends, uniform load: 3(sin(u)-u cos(u))
   --  /(u^2 sin(u)), u=pi/2*sqrt(p). Dimensionless. p in [0,4).
   --  Invalid_Input: p finite, then p<4. Not_Finite: nonfinite value.
   function Amplification_Fixed_Uniform_End (P : Real) return Result;
   --  Fixed-end moment factor at midspan, uniform load: 6(u-sin(u))
   --  /(u^2 sin(u)). Dimensionless. Errors as the end factor.
   function Amplification_Fixed_Uniform_Mid (P : Real) return Result;
   --  Fixed-end moment factor, midspan point load: tan(h)/h, h=u/2.
   --  Dimensionless. Errors as the end factor.
   function Amplification_Fixed_Point_Load (P : Real) return Result;
   --  Deflection factor of a pinned member, uniform load:
   --  24(1/cos(u)-1-u^2/2)/(5u^4). Dimensionless. p in [0,1).
   function Deflection_Amplification_Uniform_Load (P : Real) return Result;
   --  Deflection factor of a pinned member, point load: 3(tan(u)-u)/u^3.
   --  Dimensionless. p in [0,1).
   function Deflection_Amplification_Point_Load (P : Real) return Result;
   --  Deflection factor of a fixed member, uniform load, u=pi/4*sqrt(p):
   --  3(tan(u)-u)/u^3. Dimensionless. p in [0,4).
   function Deflection_Amplification_Fixed_Uniform_Load
     (P : Real) return Result;
   --  Same value as the fixed uniform load factor. Dimensionless.
   function Deflection_Amplification_Fixed_Point_Load (P : Real) return Result;
   --  Uncertain calls: one Measured number for P. The value has the bits of
   --  the plain result. The Note is near_limit when P -/+ 2 std_dev leaves
   --  [0, limit). A bad std_dev or a P outside its range raises
   --  U.Invalid_Input. Corr is the 1 by 1 correlation matrix (identity when
   --  absent).
   function Amplification_Uniform_Load (P : U.Measured) return U.Output;
   function Amplification_Uniform_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Amplification_Point_Load (P : U.Measured) return U.Output;
   function Amplification_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Amplification_Fixed_Uniform_End (P : U.Measured) return U.Output;
   function Amplification_Fixed_Uniform_End
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Amplification_Fixed_Uniform_Mid (P : U.Measured) return U.Output;
   function Amplification_Fixed_Uniform_Mid
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Amplification_Fixed_Point_Load (P : U.Measured) return U.Output;
   function Amplification_Fixed_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Deflection_Amplification_Uniform_Load
     (P : U.Measured) return U.Output;
   function Deflection_Amplification_Uniform_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Deflection_Amplification_Point_Load
     (P : U.Measured) return U.Output;
   function Deflection_Amplification_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Deflection_Amplification_Fixed_Uniform_Load
     (P : U.Measured) return U.Output;
   function Deflection_Amplification_Fixed_Uniform_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output;
   function Deflection_Amplification_Fixed_Point_Load
     (P : U.Measured) return U.Output;
   function Deflection_Amplification_Fixed_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output;

   --  Uncertain end-moment factor: Measured P and Beta, in that order. The
   --  value has the bits of the plain result. Within two std_dev of the
   --  seam beta = cos (2 u) the note is near_limit; a step across the seam
   --  makes the output unavailable. Raises U.Invalid_Input as the plain call.
   function Amplification_End_Moments (P, Beta : U.Measured) return U.Output;
   function Amplification_End_Moments
     (P, Beta : U.Measured; Corr : U.Matrix) return U.Output;
end Ricemath_Stability.Beamcolumn;
