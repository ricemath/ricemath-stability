--  Torsional and flexural-torsional buckling loads of an open section.

with Ricemath_Stability.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Stability.Torsional with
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

   --  Uncertain calls: one Measured number for each input, in the order of
   --  the plain function. The value has the bits of the plain result. Corr
   --  is the correlation matrix (identity when absent). A bad std_dev or a
   --  nominal value outside its range raises U.Invalid_Input.
   function Torsional_Load (E, G, J, Cw, L_Z, R0 : U.Measured) return U.Output;
   function Torsional_Load
     (E, G, J, Cw, L_Z, R0 : U.Measured; Corr : U.Matrix) return U.Output;
   --  For h < 1 the result is smooth. At h = 1 the result is min (Py, Pz);
   --  within two std_dev of Py = Pz it has a corner and the note is
   --  near_limit; with a std_dev on H there the output is unavailable.
   function Flexural_Torsional_Symmetric
     (Py, Pz, Hh : U.Measured) return U.Output;
   function Flexural_Torsional_Symmetric
     (Py, Pz, Hh : U.Measured; Corr : U.Matrix) return U.Output;
   --  Smallest root of the cubic. The slope is the implicit derivative of the
   --  cubic at the root. With x0 = y0 = 0 the modes are decoupled and the
   --  result is the smallest load: within two std_dev of a tie it has a
   --  corner and the note is near_limit: px. A two-std_dev interval of
   --  (x0^2 + y0^2) / r0^2 that reaches 1 gives near_limit: r0. A double
   --  root gives an unavailable output.
   function Flexural_Torsional_Load
     (Px, Py, Pz, X0, Y0, R0 : U.Measured) return U.Output;
   function Flexural_Torsional_Load
     (Px, Py, Pz, X0, Y0, R0 : U.Measured; Corr : U.Matrix) return U.Output;
end Ricemath_Stability.Torsional;
