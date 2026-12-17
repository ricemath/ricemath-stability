--  Torsional and flexural-torsional buckling loads of an open section.

generic
   type Real is digits <>;
package Ricemath_Stability.Torsional with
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

   --  (G J + pi^2 E Cw / Lz^2) / r0^2, a force. E, G are stresses; J length^4;
   --  Cw length^6 (zero allowed); Lz, R0 lengths. Invalid_Input names the
   --  first invalid input; Not_Finite marks overflow.
   function Torsional_Load (E, G, J, Cw, L_Z, R0 : Real) return Result;

   --  Smaller root of h P^2 - (Py + Pz) P + Py Pz = 0, h in (0, 1], a force.
   --  Py, Pz are forces. Invalid_Input names the first invalid input;
   --  Not_Finite marks overflow.
   function Flexural_Torsional_Symmetric (Py, Pz, H : Real) return Result;

   --  Smallest root of the flexural-torsional cubic, a force. Px, Py, Pz are
   --  forces; X0, Y0, R0 lengths, r0^2 > x0^2 + y0^2. Invalid_Input names the
   --  first invalid input; Not_Finite marks overflow; Not_Converged marks a
   --  failed bisection.
   function Flexural_Torsional_Load
     (Px, Py, Pz, X0, Y0, R0 : Real) return Result;
end Ricemath_Stability.Torsional;
