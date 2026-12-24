with Interfaces;

--  Basic Float operations. Constants first round in binary64, as in Rust.

generic
   type Real is digits <>;
package Ricemath_Stability.Float_Helpers with
    SPARK_Mode => Off  --  IEEE special values are outside SPARK arithmetic.
is
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := 3.141592653589793;
   Half_Pi_64      : constant Long_Float := 1.5707963267948966;
   Pi              : constant Real := Real (Pi_64);
   Frac_Pi_2       : constant Real := Real (Half_Pi_64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max_Value       : constant Real := Real'Last;
   Min_Positive    : constant Real := Real (2.0**(Real'Machine_Emin - 1));
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));
   function From_U32 (Value : Interfaces.Unsigned_32) return Real
   is (Real (Value));
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));
   function Abs_Value (Value : Real) return Real
   is (abs Value);
   function Is_Nan (Value : Real) return Boolean
   is (Value /= Value);
   function Is_Finite (Value : Real) return Boolean
   is (not Is_Nan (Value) and then abs Value <= Real'Last);
   function Min (Left, Right : Real) return Real;
   function Max (Left, Right : Real) return Real;
   function Infinity return Real;
   function Nan return Real;
end Ricemath_Stability.Float_Helpers;
