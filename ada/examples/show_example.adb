with Ada.Text_IO;
with Doc_Example;

--  Print the output of the example of docs/ada.md.

procedure Show_Example is
begin
   Ada.Text_IO.Put (Doc_Example.Output);
end Show_Example;
