Imports System
Imports System.Globalization
Imports RiceMath.Stability

Module Example
    Sub Main()
        Dim load As Double = Stability.EulerLoad(200000.0, 1000000.0, 3000.0)
        Console.WriteLine("Euler load: " & load.ToString("F6", CultureInfo.InvariantCulture) & " N")
        Try
            Stability.EulerLoad(200000.0, 1000000.0, 0.0)
        Catch problem As StabilityException
            Console.WriteLine(problem.Kind.ToString() & ": " & problem.Field & ": " & problem.Reason)
        End Try
        Dim measured As UncertainResult = Stability.EulerLoad(
            New Measured(200000.0, 20.0), New Measured(8.0, 0.0008), New Measured(4.0, 0.0004))
        Console.WriteLine("Value: " & measured.Value.ToString("F3", CultureInfo.InvariantCulture) &
            " +/- " & measured.StdDev.ToString("F3", CultureInfo.InvariantCulture))
        Dim near As UncertainResult = Stability.EulerLoad(
            New Measured(200000.0, 20.0), New Measured(8.0, 0.0008), New Measured(4.0, 2.5))
        Console.WriteLine("Warning: " & near.Warnings(0))
    End Sub
End Module
