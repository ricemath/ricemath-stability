package body Ricemath_Stability.Float_Helpers
  with SPARK_Mode => Off  --  IEEE special values are outside SPARK arithmetic.
is
   function Min (Left, Right : Real) return Real is
   begin
      if Left < Right then
         return Left;
      end if;
      return Right;
   end Min;

   function Max (Left, Right : Real) return Real is
   begin
      if Left > Right then
         return Left;
      end if;
      return Right;
   end Max;

   function Infinity return Real is
      function Product (Left, Right : Real) return Real
      is (Left * Right);
   begin
      return Product (Real'Last, Two);
   end Infinity;

   function Nan return Real is
      Inf : constant Real := Infinity;
   begin
      return Inf - Inf;
   end Nan;
end Ricemath_Stability.Float_Helpers;
