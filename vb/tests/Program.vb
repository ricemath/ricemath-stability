Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Stability

' Visual Basic checks of the C# assembly. It replays the data that the C# tests replay, one function of each form.
Module Program
    Private failures As Integer

    Function Main() As Integer
        Dim root As String = FindRoot()
        If String.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_STABILITY_LIB")) Then
            Environment.SetEnvironmentVariable("RICEMATH_STABILITY_LIB", Path.Combine(root, "target", "release", "libricemath_stability_capi.so"))
        End If
        Run("numbers only (Double)", Sub() ReplayNumbers(root))
        Run("Single", Sub() ReplaySingle(root))
        Run("structure (PlateResult)", Sub() ReplayStructure(root))
        Run("measured number", Sub() ReplayMeasured(root))
        Run("array (Propagate)", Sub() ReplayArray(root))
        Run("rejected input", AddressOf Rejected)
        Run("function names of the page", Sub() PageNames(root))
        Console.WriteLine(If(failures = 0, "vb tests: ok", "vb tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok: " & name)
        Catch problem As Exception
            failures += 1
            Console.WriteLine("FAIL: " & name & ": " & problem.Message)
        End Try
    End Sub

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function FindRoot() As String
        For Each start As String In New String() {Directory.GetCurrentDirectory(), AppContext.BaseDirectory}
            Dim d As DirectoryInfo = New DirectoryInfo(start)
            While d IsNot Nothing
                If File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_stability.h")) Then
                    Return d.FullName
                End If
                d = d.Parent
            End While
        Next
        Throw New InvalidOperationException("repository root not found")
    End Function

    Private Function Number(text As String) As Double
        Select Case text
            Case "nan"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    ' Rows of one function from the replay tables that the C# tests read.
    Private Function Rows(root As String, name As String, isSingle As Boolean) As List(Of String())
        Dim files As New List(Of String)
        files.Add(Path.Combine(root, "tests", "fixtures", If(isSingle, "cases_f32.tsv", "cases.tsv")))
        For Each p As String In Directory.GetFiles(Path.Combine(root, "tests", "data"), "*.tsv")
            If Path.GetFileName(p) <> "uncertain_reference.tsv" AndAlso p.EndsWith("_f32.tsv", StringComparison.Ordinal) = isSingle Then
                files.Add(p)
            End If
        Next
        Dim result As New List(Of String())
        For Each file As String In files
            For Each line As String In System.IO.File.ReadAllLines(file)
                If line.StartsWith("#"c) OrElse line.StartsWith("function", StringComparison.Ordinal) Then Continue For
                Dim c As String() = line.Split(vbTab(0))
                If c(0) = name Then result.Add(c)
            Next
        Next
        Check(result.Count > 0, "no rows for " & name)
        Return result
    End Function

    Private Function Tolerance(c As String(), isSingle As Boolean) As Double
        Dim eps As Double = If(isSingle, Math.Pow(2, -23), Math.Pow(2, -52))
        Return Number(c(8)) * eps * Number(c(7))
    End Function

    ' A row with an error in the data must give an exception with that kind and field.
    Private Sub CheckRejected(c As String(), e As StabilityException)
        If c(5).StartsWith("InvalidInput:", StringComparison.Ordinal) Then
            Check(e.Kind = StabilityErrorKind.InvalidInput, "kind: " & String.Join(" ", c))
            Check(e.Field = c(5).Substring("InvalidInput:".Length), "field: " & String.Join(" ", c))
        End If
    End Sub

    Private Sub ReplayNumbers(root As String)
        Dim count As Integer
        For Each c As String() In Rows(root, "euler_load", False)
            Dim a As String() = c(3).Split(","c)
            Try
                Dim value As Double = Stability.EulerLoad(Number(a(0)), Number(a(1)), Number(a(2)))
                Check(c(5) = "-", "expected an error: " & String.Join(" ", c))
                Check(Math.Abs(value - Number(c(6))) <= Tolerance(c, False), "mismatch: " & String.Join(" ", c))
            Catch e As StabilityException
                Check(c(5) <> "-", "unexpected error: " & String.Join(" ", c))
                CheckRejected(c, e)
            End Try
            count += 1
        Next
        Check(count > 3, "few rows")
    End Sub

    Private Sub ReplaySingle(root As String)
        Dim count As Integer
        For Each c As String() In Rows(root, "euler_load", True)
            Dim a As String() = c(3).Split(","c)
            Try
                Dim value As Single = Stability.EulerLoad(CSng(Number(a(0))), CSng(Number(a(1))), CSng(Number(a(2))))
                Check(c(5) = "-", "expected an error: " & String.Join(" ", c))
                Check(Math.Abs(CDbl(value) - Number(c(6))) <= Tolerance(c, True), "mismatch: " & String.Join(" ", c))
            Catch e As StabilityException
                Check(c(5) <> "-", "unexpected error: " & String.Join(" ", c))
                CheckRejected(c, e)
            End Try
            count += 1
        Next
        Check(count > 1, "few rows")
    End Sub

    Private Sub ReplayStructure(root As String)
        Dim count As Integer
        For Each c As String() In Rows(root, "plate_k_compression", False)
            Try
                Dim r As PlateResult(Of Double) = Stability.PlateKCompression(Number(c(3)))
                Check(c(5) = "-", "expected an error: " & String.Join(" ", c))
                Dim value As Double = If(c(4) = "0", r.K, r.M)
                Check(Math.Abs(value - Number(c(6))) <= Tolerance(c, False), "mismatch: " & String.Join(" ", c))
            Catch e As StabilityException
                Check(c(5) <> "-", "unexpected error: " & String.Join(" ", c))
                CheckRejected(c, e)
            End Try
            count += 1
        Next
        Check(count > 1, "few rows")
    End Sub

    Private Sub ReplayMeasured(root As String)
        Dim count As Integer
        For Each line As String In System.IO.File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.StartsWith("#"c) OrElse line.StartsWith("function", StringComparison.Ordinal) Then Continue For
            Dim f As String() = line.Split(vbTab(0))
            If f(0) <> "euler_load" OrElse f(3) = "linked" Then Continue For
            Dim values As Double() = f(1).Split(","c).Select(AddressOf Number).ToArray()
            Dim devs As Double() = f(2).Split(","c).Select(AddressOf Number).ToArray()
            Dim gradient As Double() = f(4).Split(","c).Select(AddressOf Number).ToArray()
            Dim expected As Double = Number(f(5))
            Dim r As UncertainResult = Stability.EulerLoad(
                New Measured(values(0), devs(0)), New Measured(values(1), devs(1)), New Measured(values(2), devs(2)))
            Check(BitConverter.DoubleToInt64Bits(r.Value) = BitConverter.DoubleToInt64Bits(Stability.EulerLoad(values(0), values(1), values(2))), "value bits")
            Dim scale As Double = 0.0
            For i As Integer = 0 To gradient.Length - 1
                Check(Math.Abs(r.Gradient(i) - gradient(i)) <= 1.0E-9 * Math.Max(Math.Abs(gradient(i)), 1.0E-200), "gradient " & i.ToString(CultureInfo.InvariantCulture))
                scale += Math.Abs(gradient(i) * devs(i))
            Next
            Check(Math.Abs(r.StdDev - expected) <= 1.0E-9 * Math.Max(scale, expected), "std_dev " & r.StdDev.ToString(CultureInfo.InvariantCulture))
            count += 1
        Next
        Check(count > 0, "no measured rows")
    End Sub

    Private Sub ReplayArray(root As String)
        Dim values As Double() = {200000.0, 8.0, 4.0}
        Dim devs As Double() = {20.0, 0.0008, 0.0004}
        Dim none As Double() = Array.Empty(Of Double)()
        Dim viaArray As UncertainResult() = Stability.Propagate("euler_load", 1, values, devs, none)
        Dim direct As UncertainResult = Stability.EulerLoad(
            New Measured(values(0), devs(0)), New Measured(values(1), devs(1)), New Measured(values(2), devs(2)))
        Check(viaArray.Length = 1, "one output")
        Check(BitConverter.DoubleToInt64Bits(viaArray(0).Value) = BitConverter.DoubleToInt64Bits(direct.Value), "value bits")
        Check(Math.Abs(viaArray(0).StdDev - direct.StdDev) <= 1.0E-9 * direct.StdDev, "std_dev")
    End Sub

    Private Sub Rejected()
        Dim caught As StabilityException = Nothing
        Try
            Stability.EulerLoad(1.0, 1.0, 0.0)
        Catch e As StabilityException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = StabilityErrorKind.InvalidInput, "kind")
        Check(caught.Field = "l_eff", "field " & caught.Field)
        Check(caught.Reason = "must be finite and greater than 0", "reason " & caught.Reason)
    End Sub

    Private Function Pascal(snake As String) As String
        Return String.Concat(snake.Split("_"c).Select(Function(p) Char.ToUpperInvariant(p(0)) & p.Substring(1)))
    End Function

    ' Each "### `Name`" header of the page must name a method of the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = System.IO.File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As New HashSet(Of String)(GetType(Stability).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer
        For Each m As Match In Regex.Matches(page, "^### `(\w+)`", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "page names a function that the assembly lacks: " & m.Groups(1).Value)
            count += 1
        Next
        Check(count > 40, "few names on the page: " & count.ToString(CultureInfo.InvariantCulture))
        Check(Pascal("euler_load") = "EulerLoad", "name rule")
    End Sub
End Module
