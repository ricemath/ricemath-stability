package body Ricemath_Stability.Generic_Results
  with SPARK_Mode => Off  --  Float arithmetic units are not proved.
is

   function Check_Finite (Name : String; V : Real) return Result is
   begin
      if V'Valid and then V <= Real'Last and then V >= Real'First then
         return Success (V);
      end if;
      return Failed (Invalid (Name, "must be finite"));
   end Check_Finite;

end Ricemath_Stability.Generic_Results;
