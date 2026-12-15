--  Test code: the reader of tests/fixtures/*.tsv (rules of tests/common).

package Fixture_Reader
  with SPARK_Mode => Off  --  The test reader stores IEEE special values.
is

   Max_Args : constant := 8;

   --  A number field: nan, inf, -inf, a decimal text; "-" gives NaN.
   function Number (Field : String; Ok : out Boolean) return Long_Float;

   type Arg_Array is array (1 .. Max_Args) of Long_Float;

   type Row is record
      Function_Name : String (1 .. 28) := [others => ' '];
      Function_Len  : Natural := 0;
      Method        : String (1 .. 4) := [others => ' '];
      Method_Len    : Natural := 0;
      Label         : String (1 .. 32) := [others => ' '];
      Label_Len     : Natural := 0;
      Arg_Count     : Natural := 0;
      Args          : Arg_Array := [others => 0.0];
      Index         : Natural := 0;
      Error         : String (1 .. 40) := [others => ' '];
      Error_Len     : Natural := 0;
      O, Scale, K   : Long_Float := 0.0;
      Has_X         : Boolean := False;
      X             : Long_Float := 0.0;
   end record;

   type Row_Array is array (Positive range <>) of Row;
   type Row_Array_Access is access Row_Array;

   --  The result is a value: Ok, or the line number and the reason.
   type Table is record
      Ok     : Boolean := False;
      Line   : Natural := 0;
      Reason : String (1 .. 64) := [others => ' '];
      Count  : Natural := 0;
      Rows   : Row_Array_Access;
   end record;

   --  Parse one text (the whole file) into a table.
   function Parse (Text : String) return Table;

   function Read_File (Path : String) return Table;

   function Name_Of (R : Row) return String is
     (R.Function_Name (1 .. R.Function_Len));
   function Method_Of (R : Row) return String is
     (R.Method (1 .. R.Method_Len));
   function Error_Of (R : Row) return String is (R.Error (1 .. R.Error_Len));
   function Reason_Of (T : Table) return String;

end Fixture_Reader;
