--  Elastic buckling coefficients and stress of a rectangular plate.

with Ricemath_Stability.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Stability.Plate with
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

   --  A coefficient K and its half-wave count M.
   type Pair_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            K, M : Real;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Simply supported plate, K = min over m of (m/alpha + alpha/m)^2.
   --  Alpha = a/b has no unit. Invalid_Input names the first bad input.
   function Plate_K_Compression (Alpha : Real) return Pair_Result;

   --  Biaxial load ratio Phi in (-inf, 2]; K = min of (mu+1)^2/(mu+phi),
   --  mu = (m/alpha)^2. No unit. Invalid_Input names the first bad input.
   function Plate_K_Biaxial (Alpha, Phi : Real) return Pair_Result;

   --  K pi^2 E / (12 (1 - nu^2)) (t/b)^2, a stress. E is a stress; T, B are
   --  lengths; Nu in (-1, 1/2]. Invalid_Input names the first bad input;
   --  Not_Finite marks overflow.
   function Plate_Critical_Stress (K, E, Nu, T, B : Real) return Result;

   --  Plate with clamped loaded edges; the coefficient is the smallest over
   --  m of a bisected root. Invalid_Input names alpha; Not_Converged marks a
   --  failed search or a window too large; Not_Finite marks overflow.
   function Plate_K_Compression_Clamped (Alpha : Real) return Pair_Result;

   --  Plate with one free unloaded edge; Nu in [0, 1/2]. Invalid_Input names
   --  the first bad input, or alpha when no root is in the search interval.
   --  Not_Converged marks a failed bisection; Not_Finite marks overflow.
   function Plate_K_Compression_Free_Edge (Alpha, Nu : Real) return Result;

   --  Uncertain calls: one Measured number for each input, in the order of
   --  the plain function. The value has the bits of the plain result. Corr
   --  is the correlation matrix (identity when absent). Note is near_limit
   --  when nominal -/+ 2 std_dev leaves the range of an input.
   --  K and M of the plate coefficient: two outputs, each with the gradient
   --  of the inputs. M has standard deviation 0 away from a mode crossing;
   --  within two standard deviations of a crossing K carries near_limit:
   --  alpha and M is unavailable. A plain input error raises
   --  U.Invalid_Input.
   type K_Output (Count : Positive) is record
      K, M : U.Output (Count);
   end record;

   function Plate_K_Compression (Alpha : U.Measured) return K_Output;
   function Plate_K_Compression
     (Alpha : U.Measured; Corr : U.Matrix) return K_Output;
   function Plate_K_Biaxial (Alpha, Phi : U.Measured) return K_Output;
   function Plate_K_Biaxial
     (Alpha, Phi : U.Measured; Corr : U.Matrix) return K_Output;
   function Plate_K_Compression_Clamped (Alpha : U.Measured) return K_Output;
   function Plate_K_Compression_Clamped
     (Alpha : U.Measured; Corr : U.Matrix) return K_Output;
   function Plate_Critical_Stress
     (K, E, Nu, T, B : U.Measured) return U.Output;
   function Plate_Critical_Stress
     (K, E, Nu, T, B : U.Measured; Corr : U.Matrix) return U.Output;
   function Plate_K_Compression_Free_Edge
     (Alpha, Nu : U.Measured) return U.Output;
   function Plate_K_Compression_Free_Edge
     (Alpha, Nu : U.Measured; Corr : U.Matrix) return U.Output;
end Ricemath_Stability.Plate;
