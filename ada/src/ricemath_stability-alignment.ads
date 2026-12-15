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

   --  K = pi/x, root of (ga*gb/4)*x*x + (ga+gb)/2*(1-x/tan(x))
   --  + 2*tan(x/2)/x - 1 = 0, pi < x < 2*pi. All quantities have no unit.
   --  Invalid_Input checks positive finite ga, then gb. Not_Converged marks
   --  a failed bracket or search; Not_Finite marks a nonfinite K.
   function K_Braced (Ga, Gb : Real) return Result;

   --  K = pi/x, root of (ga*gb*x*x-36)*sinc(x)-6*(ga+gb)*cos(x) = 0
   --  on [0, pi]. All quantities have no unit. Errors as K_Braced.
   function K_Sway (Ga, Gb : Real) return Result;

   --  x=pi/k, ct=x*cos(x)/sin(x), ga=(1-2*tan(x/2)/x-gb/2*(1-ct))
   --  / (gb/4*x*x+(1-ct)/2). All quantities have no unit.
   --  Invalid_Input checks finite k in (1/2,1), then positive finite gb;
   --  an unattainable target (nonpositive or nonfinite ga) names k.
   function G_For_K_Braced (K, Gb : Real) return Result;

   --  x=pi/k, ct=x*cos(x)/sin(x), ga=(36+6*gb*ct)/(gb*x*x-6*ct).
   --  All quantities have no unit. Invalid_Input checks finite k > 1,
   --  then positive finite gb; an unattainable target names k.
   function G_For_K_Sway (K, Gb : Real) return Result;

   --  w=pi*sqrt(p), f(v)=sin(v)-v*cos(v), g(v)=v-sin(v),
   --  d=4*sin(w/2)*f(w/2): returns [w*f(w)/d, w*g(w)/d], or [4,2]
   --  at p=0. All quantities have no unit; p=P/P_euler.
   --  Invalid_Input names p unless finite in [0,4). Not_Finite marks
   --  a nonfinite component, checked in result order.
   function Stability_Functions (P : Real) return Pair_Result;
end Ricemath_Stability.Alignment;
