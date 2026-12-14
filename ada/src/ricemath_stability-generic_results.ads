--  A result of a function over one float type: a value or an error.

generic
   type Real is digits <>;
package Ricemath_Stability.Generic_Results with
    SPARK_Mode => Off  --  Float arithmetic units are not proved.
is

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Success (Value : Real) return Result
   is (Ok => True, Value => Value);

   function Failed (Failure : Error) return Result
   is (Ok => False, Failure => Failure);

   --  The Rust input check of a finite value.
   function Check_Finite (Name : String; V : Real) return Result
   with Pre => Name'Length <= Max_Text;

end Ricemath_Stability.Generic_Results;
