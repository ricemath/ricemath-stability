with Interfaces;

--  The crate root: the version and the error value type.
package Ricemath_Stability
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   --  Longest name or reason text of an invalid input.
   Max_Text : constant := 64;

   --  One kind for each variant of the Rust Error enum.
   type Status_Kind is (Invalid_Input, Not_Finite, Not_Converged);

   subtype Text_Length is Natural range 0 .. Max_Text;

   --  An error is a value, not an exception.
   type Error (Kind : Status_Kind := Not_Finite) is record
      case Kind is
         when Invalid_Input =>
            Name_Length   : Text_Length := 0;
            Reason_Length : Text_Length := 0;
            Name          : String (1 .. Max_Text) := (others => ' ');
            Reason        : String (1 .. Max_Text) := (others => ' ');
         when Not_Finite =>
            null;
         when Not_Converged =>
            Steps : Interfaces.Unsigned_32 := 0;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function Not_Finite_Error return Error
   is (Kind => Not_Finite);

   function Not_Converged_Error (Steps : Interfaces.Unsigned_32) return Error
   is (Kind => Not_Converged, Steps => Steps);

   --  The Rust Display text of the error.
   function Display (E : Error) return String;

end Ricemath_Stability;
