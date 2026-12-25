--  Numbers with a standard deviation, and the note of an uncertain result.

generic
   type Real is digits <>;
package Ricemath_Stability.Uncertain with
    SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   --  A nominal value and its standard deviation, in the units of the input.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;

   --  An input with no uncertainty.
   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => 0.0);

   type Vector is array (Positive range <>) of Real;
   type Matrix is array (Positive range <>, Positive range <>) of Real;

   --  Raised for a bad std_dev or for a nominal value outside its range.
   --  The message names the input and the reason.
   Invalid_Input : exception;

   --  Raised when the value of an unavailable output is read.
   Unavailable_Output : exception;

   type Note_Kind is (None, Near_Limit, Unavailable);
   Max_Note : constant := 96;
   type Note is record
      Kind   : Note_Kind := None;
      Length : Natural range 0 .. Max_Note := 0;
      Text   : String (1 .. Max_Note) := [others => ' '];
   end record;

   --  "", "near_limit: <input>" or "unavailable: <reason>".
   function Image (N : Note) return String;
   function Near_Limit_Note (Input : String) return Note;
   function Unavailable_Note (Reason : String) return Note;

   --  The result of one output: value, std_dev, gradient and note.
   type Output (Count : Positive) is record
      Plain    : Real;
      Std_Dev  : Real;
      Gradient : Vector (1 .. Count);
      Note     : Uncertain.Note;
   end record;

   --  The value, with the bits of the plain result. Raises
   --  Unavailable_Output when the note says unavailable.
   function Value (O : Output) return Real;

   --  Raise Invalid_Input when a std_dev is negative, infinite or NaN.
   procedure Check_Std_Dev (Names : String; Inputs : Vector);

   --  Std_Dev from the gradient G, the deviations U and the correlation R.
   function Combine (G, U : Vector; R : Matrix) return Real;
   function Identity (N : Positive) return Matrix;

   --  A note with no warning.
   Clear : constant Note :=
     (Kind => None, Length => 0, Text => [others => ' ']);

   --  The first note of A, or B when A has none.
   function First (A, B : Note) return Note;

   --  Near_limit of one input with a std_dev: nominal -/+ 2 std_dev reaches
   --  Low (or goes below Low when Closed).
   function Limit
     (Name : String; V, Sd, Low : Real; Closed : Boolean) return Note;

   --  Near_limit of the first input (in the order of Names, a list with
   --  commas) whose range is value > 0, except the input At_Closed, whose
   --  range is value >= 0 (0 for none), and the input Skip (0 for none).
   function Positive_Note
     (Names     : String;
      Xs, Us    : Vector;
      At_Closed : Natural := 0;
      Skip      : Natural := 0) return Note;

   --  The output of a call whose plain result succeeded: checks the std_dev,
   --  combines G, and gives the unavailable note for a nonfinite gradient.
   function Finish
     (Names : String;
      Us    : Vector;
      Plain : Real;
      G     : Vector;
      Corr  : Matrix;
      N     : Note) return Output;

   --  An output whose note is unavailable (the value read raises).
   function Unavailable_Result
     (Count : Positive; Plain : Real; Reason : String) return Output;
end Ricemath_Stability.Uncertain;
