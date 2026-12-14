with AUnit.Reporter.Text;
with AUnit.Run;
with All_Suites;
with Ada.Command_Line;

procedure Run_Tests is
   use type AUnit.Status;
   function Run is new AUnit.Run.Test_Runner_With_Status (All_Suites.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Run (Reporter);
begin
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
