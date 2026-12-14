with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases;
use AUnit.Test_Cases.Registration;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Stability; use Ricemath_Stability;

package body Real_Tests is

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
      Prefix : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Found and then not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                = Prefix
            then
               Found := True;
               Assert
                 (Line (Line'First + Prefix'Length .. Line'Last)
                  = Version & """",
                  "Version differs from Cargo.toml");
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "no version line in Cargo.toml");
   end Test_Version;

   procedure Test_Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Display (Invalid ("e", "must be finite"))
              = "invalid input e: must be finite", "invalid input text");
      Assert (Display (Invalid ("", "")) = "invalid input : ", "empty text");
      Assert (Display (Not_Finite_Error)
              = "the result is not finite in the type", "not finite text");
      Assert (Display (Not_Converged_Error (0))
              = "no convergence after 0 steps", "zero steps text");
      Assert (Display (Not_Converged_Error (4_294_967_295))
              = "no convergence after 4294967295 steps", "max steps text");
   end Test_Error_Text;

   procedure Test_Check_Finite (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Good : constant Results.Result := Results.Check_Finite ("x", 1.5);
      Bad  : constant Results.Result :=
        Results.Check_Finite ("x", Real'Last * 2.0 / 2.0);
   begin
      Assert (Good.Ok and then Good.Value = 1.5, "finite value");
      Assert (Bad.Ok, "the largest value is finite");
      Assert (Ada.Strings.Fixed.Index ("abc", "b") = 2, "harness check");
   end Test_Check_Finite;

   overriding procedure Register_Tests (T : in out Test) is
   begin
      Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Text'Unrestricted_Access, "Error texts");
      Register_Routine
        (T, Test_Check_Finite'Unrestricted_Access, "Check_Finite");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Real tests");
   end Name;

end Real_Tests;
