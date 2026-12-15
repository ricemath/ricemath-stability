with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
use AUnit.Test_Cases.Registration;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Stability; use Ricemath_Stability;

--  The test runner: the same tests run for Float and Long_Float.
procedure Run_Tests is

   generic
      type Real is digits <>;
   package Real_Tests is
      type Test is new AUnit.Test_Cases.Test_Case with null record;
      overriding procedure Register_Tests (T : in out Test);
      overriding function Name (T : Test) return AUnit.Message_String;
   end Real_Tests;

   package body Real_Tests is

      procedure Test_Version
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         File   : Ada.Text_IO.File_Type;
         Found  : Boolean := False;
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

      procedure Test_Error_Text
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
      begin
         Assert (Real'Digits >= 6, "the float type has too few digits");
         Assert (Display (Invalid ("e", "must be finite"))
                 = "invalid input e: must be finite", "invalid input text");
         Assert (Display (Invalid ("", "")) = "invalid input : ",
                 "empty text");
         Assert (Display (Not_Finite_Error)
                 = "the result is not finite in the type",
                 "not finite text");
         Assert (Display (Not_Converged_Error (0))
                 = "no convergence after 0 steps", "zero steps text");
         Assert (Display (Not_Converged_Error (4_294_967_295))
                 = "no convergence after 4294967295 steps",
                 "max steps text");
      end Test_Error_Text;

      overriding procedure Register_Tests (T : in out Test) is
      begin
         Register_Routine
           (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
         Register_Routine
           (T, Test_Error_Text'Unrestricted_Access, "Error texts");
      end Register_Tests;

      overriding function Name (T : Test) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Real tests");
      end Name;

   end Real_Tests;

   package Float_Tests is new Real_Tests (Float);
   package Long_Tests is new Real_Tests (Long_Float);

   Float_Case : aliased Float_Tests.Test;
   Long_Case  : aliased Long_Tests.Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Float_Case'Access);
      Result.Add_Test (Long_Case'Access);
      return Result;
   end Suite;

   use type AUnit.Status;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Run (Reporter);
begin
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
