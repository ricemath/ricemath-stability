with Ada.Strings.Fixed;

package body Ricemath_Stability
  with SPARK_Mode => Off  --  String building with 'Image is not in SPARK.
is

   function Invalid (Name, Reason : String) return Error is
      Result : Error (Invalid_Input);
   begin
      Result.Name_Length := Name'Length;
      Result.Reason_Length := Reason'Length;
      Result.Name (1 .. Name'Length) := Name;
      Result.Reason (1 .. Reason'Length) := Reason;
      return Result;
   end Invalid;

   function Display (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return
              "invalid input "
              & E.Name (1 .. E.Name_Length)
              & ": "
              & E.Reason (1 .. E.Reason_Length);

         when Not_Finite    =>
            return "the result is not finite in the type";

         when Not_Converged =>
            return
              "no convergence after "
              & Ada.Strings.Fixed.Trim
                  (Interfaces.Unsigned_32'Image (E.Steps), Ada.Strings.Left)
              & " steps";
      end case;
   end Display;

end Ricemath_Stability;
