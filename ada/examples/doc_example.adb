with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Stability;
with Ricemath_Stability.Beamcolumn;
with Ricemath_Stability.Euler;
with Ricemath_Stability.Plate;

package body Doc_Example is

   package Euler is new Ricemath_Stability.Euler (Long_Float);
   package Plate is new Ricemath_Stability.Plate (Long_Float);
   package Beam is new Ricemath_Stability.Beamcolumn (Long_Float);

   LF : constant Character := ASCII.LF;

   --  A number with four digits after the point.
   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 40);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   function Output return String is
      --  Use N and m: E is in N/m**2, I in m**4, L_Eff in m.
      Load : constant Euler.Result := Euler.Euler_Load (200.0e9, 8.0e-6, 4.0);
      Wave : constant Plate.Pair_Result := Plate.Plate_K_Compression (1.5);
      Grow : constant Beam.Result := Beam.Amplification_Uniform_Load (0.5);
      Bad  : constant Euler.Result := Euler.Euler_Load (0.0, 1.0, 1.0);
   begin
      if not Load.Success or else not Wave.Success or else not Grow.Success
      then
         return "error" & LF;
      end if;
      return
        "euler_load: " & Image (Load.Value) & " N" & LF
        & "plate_k_compression: k " & Image (Wave.K)
        & " at m " & Image (Wave.M) & LF
        & "amplification_uniform_load: " & Image (Grow.Value) & LF
        & "error: " & Ricemath_Stability.Display (Bad.Fault) & LF;
   end Output;

end Doc_Example;
