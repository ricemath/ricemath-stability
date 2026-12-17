--  Elastic alignment equations and member stability functions.

generic
   type Real is digits <>;
package Ricemath_Stability.Alignment with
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
   type Values is array (1 .. 2) of Real;
   type Pair_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Values;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  K=pi/x: (ga*gb/4)*x*x+(ga+gb)/2*(1-x/tan(x))
   --  +2*tan(x/2)/x-1=0, pi<x<2*pi. Dimensionless inputs and output.
   --  Invalid_Input: positive finite ga, then gb; Not_Converged: search;
   --  Not_Finite: nonfinite K.
   function K_Braced (Ga, Gb : Real) return Result;
   --  K=pi/x: (ga*gb*x*x-36)*sinc(x)-6*(ga+gb)*cos(x)=0, x in [0,pi].
   --  Dimensionless inputs and output. Errors as K_Braced.
   function K_Sway (Ga, Gb : Real) return Result;
   --  x=pi/k, ct=x*cos(x)/sin(x): (1-2*tan(x/2)/x-gb/2*(1-ct))
   --  /(gb/4*x*x+(1-ct)/2). Dimensionless inputs and output. Invalid_Input:
   --  finite k in (1/2,1), then positive finite gb; unattainable ga names k.
   function G_For_K_Braced (K, Gb : Real) return Result;
   --  x=pi/k, ct=x*cos(x)/sin(x): (36+6*gb*ct)/(gb*x*x-6*ct).
   --  Dimensionless inputs and output. Invalid_Input: finite k>1, then
   --  positive finite gb; nonpositive or nonfinite ga names k.
   function G_For_K_Sway (K, Gb : Real) return Result;
   --  w=pi*sqrt(p), f(v)=sin(v)-v*cos(v), g(v)=v-sin(v),
   --  d=4*sin(w/2)*f(w/2): [w*f(w)/d,w*g(w)/d], or [4,2] at p=0.
   --  Dimensionless; p=P/P_euler. Invalid_Input: p outside finite [0,4).
   --  Not_Finite: nonfinite component, checked in result order.
   function Stability_Functions (P : Real) return Pair_Result;
end Ricemath_Stability.Alignment;
