      *> Replay the reference cases of the repository through the COBOL binding.
      *> Run from the repository root: the paths of the files are relative to it.
      *> The NaN and infinity bit patterns assume a little-endian machine.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASE-FILE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD CASE-FILE.
       01 CASE-LINE PIC X(1024).
       WORKING-STORAGE SECTION.
       COPY "ricemath-stability-codes.cpy".
       COPY "ricemath-stability-names.cpy".
       01 WS-PATH PIC X(128).
       01 WS-STATUS PIC XX.
       01 WS-GROUPS.
          05 FILLER PIC X(32) VALUE "fixtures/cases".
          05 FILLER PIC X(32) VALUE "data/alignment_inverse".
          05 FILLER PIC X(32) VALUE "data/beamcolumn_deflection".
          05 FILLER PIC X(32) VALUE "data/beamcolumn_fixed".
          05 FILLER PIC X(32) VALUE "data/foundation".
          05 FILLER PIC X(32) VALUE "data/ltb_mono".
          05 FILLER PIC X(32) VALUE "data/plate_clamped".
          05 FILLER PIC X(32) VALUE "data/plate_free".
          05 FILLER PIC X(32) VALUE "data/secant_unequal".
          05 FILLER PIC X(32) VALUE "data/stepped_column".
          05 FILLER PIC X(32) VALUE "data/tangent_modulus".
       01 WS-GROUP-TABLE REDEFINES WS-GROUPS.
          05 WS-GROUP PIC X(32) OCCURS 11.
       01 G PIC 9(4).
       01 N PIC 9(4).
       01 I PIC 9(4).
       01 PTR PIC 9(4).
       01 ROWS PIC 9(6) VALUE 0.
       01 FAILURES PIC 9(6) VALUE 0.
       01 SINGLE PIC 9 VALUE 0.
       01 SEEN-TABLE.
          05 SEEN PIC 9 OCCURS RM-FUNCTION-COUNT VALUE 0.
       01 FLD-TABLE.
          05 FLD PIC X(256) OCCURS 10.
       01 TOKEN PIC X(64).
       01 NAME PIC X(64).
       01 A64-AREA.
          05 A64 COMP-2 OCCURS 16.
       01 A64-BYTES REDEFINES A64-AREA PIC X(128).
       01 A32-AREA.
          05 A32 COMP-1 OCCURS 16.
       01 A32-BYTES REDEFINES A32-AREA PIC X(64).
       01 O64-AREA.
          05 O64 COMP-2 OCCURS 2.
       01 O32-AREA.
          05 O32 COMP-1 OCCURS 2.
       01 RM-CODE USAGE SIGNED-INT.
       01 RM-KIND USAGE SIGNED-INT.
       01 RM-DETAIL.
          COPY "ricemath-stability-detail.cpy".
       01 KNOWN PIC 9.
       01 OK PIC 9.
       01 OUT-AT PIC 9(4).
       01 Y COMP-2.
       01 EXPECT COMP-2.
       01 SCALE-V COMP-2.
       01 K COMP-2.
       01 X COMP-2.
       01 BOUND COMP-2.
       01 DIFF COMP-2.
       01 EPS64 COMP-2 VALUE 2.220446049250313E-16.
       01 EPS32 COMP-2 VALUE 1.1920928955078125E-7.
       01 WANT PIC X(256).
       01 PARSE-IN PIC X(256).
       01 PARSE-OUT COMP-2.
       PROCEDURE DIVISION.
       MAIN.
           PERFORM VARYING G FROM 1 BY 1 UNTIL G > 11
               MOVE 0 TO SINGLE
               MOVE SPACES TO WS-PATH
               STRING "tests/" FUNCTION TRIM(WS-GROUP(G)) ".tsv"
                   DELIMITED BY SIZE INTO WS-PATH
               PERFORM REPLAY-FILE
               MOVE 1 TO SINGLE
               MOVE SPACES TO WS-PATH
               STRING "tests/" FUNCTION TRIM(WS-GROUP(G)) "_f32.tsv"
                   DELIMITED BY SIZE INTO WS-PATH
               PERFORM REPLAY-FILE
           END-PERFORM
           PERFORM VARYING N FROM 1 BY 1 UNTIL N > RM-FUNCTION-COUNT
               IF SEEN(N) = 0
                   DISPLAY "no case of "
                       FUNCTION TRIM(RM-FUNCTION-NAME(N))
                   ADD 1 TO FAILURES
               END-IF
           END-PERFORM
           DISPLAY "replay: " ROWS " rows, " FAILURES " failures"
           IF FAILURES > 0 OR ROWS = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       REPLAY-FILE.
           OPEN INPUT CASE-FILE
           IF WS-STATUS NOT = "00"
               DISPLAY "cannot open " FUNCTION TRIM(WS-PATH)
               ADD 1 TO FAILURES
           ELSE
               PERFORM UNTIL WS-STATUS NOT = "00"
                   READ CASE-FILE
                       AT END CONTINUE
                       NOT AT END
                           IF CASE-LINE(1:1) NOT = "#"
                              AND CASE-LINE(1:8) NOT = "function"
                               PERFORM SPLIT-LINE
                               PERFORM REPLAY-ROW
                           END-IF
                   END-READ
               END-PERFORM
               CLOSE CASE-FILE
           END-IF.

       SPLIT-LINE.
           MOVE 1 TO PTR
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 10
               MOVE SPACES TO FLD(I)
               UNSTRING CASE-LINE DELIMITED BY X"09"
                   INTO FLD(I) WITH POINTER PTR
               END-UNSTRING
           END-PERFORM.

       SET-ARGS.
           MOVE LOW-VALUES TO A64-BYTES A32-BYTES
           MOVE 1 TO PTR
           MOVE 0 TO N
           PERFORM UNTIL PTR > 256 OR FLD(4)(PTR:1) = SPACE
               MOVE SPACES TO TOKEN
               UNSTRING FLD(4) DELIMITED BY "," OR SPACE
                   INTO TOKEN WITH POINTER PTR
               END-UNSTRING
               ADD 1 TO N
               EVALUATE FUNCTION TRIM(TOKEN)
                   WHEN "nan"
                       MOVE X"000000000000F87F"
                           TO A64-BYTES((N - 1) * 8 + 1:8)
                       MOVE X"0000C07F" TO A32-BYTES((N - 1) * 4 + 1:4)
                   WHEN "inf"
                       MOVE X"000000000000F07F"
                           TO A64-BYTES((N - 1) * 8 + 1:8)
                       MOVE X"0000807F" TO A32-BYTES((N - 1) * 4 + 1:4)
                   WHEN "-inf"
                       MOVE X"000000000000F0FF"
                           TO A64-BYTES((N - 1) * 8 + 1:8)
                       MOVE X"000080FF" TO A32-BYTES((N - 1) * 4 + 1:4)
                   WHEN OTHER
                       MOVE TOKEN TO PARSE-IN
                       PERFORM PARSE-REAL
                       MOVE PARSE-OUT TO A64(N)
                       MOVE A64(N) TO A32(N)
               END-EVALUATE
           END-PERFORM.

       REPLAY-ROW.
           MOVE FLD(1) TO NAME
           IF SINGLE = 1
               MOVE SPACES TO NAME
               STRING FUNCTION TRIM(FLD(1)) "_f32" DELIMITED BY SIZE
                   INTO NAME
           END-IF
           PERFORM SET-ARGS
           MOVE FUNCTION NUMVAL(FLD(5)) TO OUT-AT
           MOVE -7 TO O64(1) O64(2) O32(1) O32(2)
           CALL "RMDISPATCH" USING NAME A64-AREA A32-AREA O64-AREA
               O32-AREA RM-CODE RM-DETAIL KNOWN
           END-CALL
           ADD 1 TO ROWS
           MOVE 0 TO OK
           IF KNOWN = 1
               PERFORM VARYING N FROM 1 BY 1
                       UNTIL N > RM-FUNCTION-COUNT
                   IF RM-FUNCTION-NAME(N) = NAME
                       MOVE 1 TO SEEN(N)
                   END-IF
               END-PERFORM
               IF FLD(6) NOT = "-"
                   PERFORM CHECK-ERROR
               ELSE
                   PERFORM CHECK-VALUE
               END-IF
           END-IF
           IF OK = 0
               ADD 1 TO FAILURES
               DISPLAY "failed: " FUNCTION TRIM(NAME) " "
                   FUNCTION TRIM(FLD(3)) " " FUNCTION TRIM(FLD(4))
                   " code " RM-CODE
           END-IF.

       CHECK-ERROR.
           CALL "rm_stability_error_kind" USING BY VALUE RM-CODE
               RETURNING RM-KIND
           END-CALL
           MOVE FLD(6) TO WANT
      *> The C library ends the texts of the detail with a zero byte.
           INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
           EVALUATE TRUE
               WHEN WANT(1:13) = "InvalidInput:"
                   IF RM-KIND = RM-STABILITY-INVALID-INPUT
                      AND FUNCTION TRIM(RM-DETAIL-FIELD) =
                          FUNCTION TRIM(WANT(14:))
                       MOVE 1 TO OK
                   END-IF
               WHEN WANT = "NotFinite"
                   IF RM-KIND = RM-STABILITY-NOT-FINITE
                       MOVE 1 TO OK
                   END-IF
               WHEN WANT = "NotConverged"
                   IF RM-KIND = RM-STABILITY-NOT-CONVERGED
                       MOVE 1 TO OK
                   END-IF
           END-EVALUATE
           IF O64(1) NOT = -7 OR O64(2) NOT = -7
              OR O32(1) NOT = -7 OR O32(2) NOT = -7
               MOVE 0 TO OK
           END-IF.

       CHECK-VALUE.
           MOVE FLD(7) TO PARSE-IN
           PERFORM PARSE-REAL
           MOVE PARSE-OUT TO EXPECT
           MOVE FLD(8) TO PARSE-IN
           PERFORM PARSE-REAL
           MOVE PARSE-OUT TO SCALE-V
           MOVE FLD(9) TO PARSE-IN
           PERFORM PARSE-REAL
           MOVE PARSE-OUT TO K
           IF SINGLE = 1
               MOVE O32(OUT-AT + 1) TO Y
               COMPUTE BOUND = K * EPS32 * SCALE-V
           ELSE
               MOVE O64(OUT-AT + 1) TO Y
               COMPUTE BOUND = K * EPS64 * SCALE-V
           END-IF
           COMPUTE DIFF = FUNCTION ABS(Y - EXPECT)
           IF RM-CODE = RM-STABILITY-OK AND DIFF <= BOUND
               MOVE 1 TO OK
               IF FLD(10) NOT = "-"
                   MOVE FLD(10) TO PARSE-IN
                   PERFORM PARSE-REAL
                   MOVE PARSE-OUT TO X
                   COMPUTE DIFF = FUNCTION ABS(Y - X)
                   COMPUTE BOUND = BOUND + FUNCTION ABS(X - EXPECT)
                   IF DIFF > BOUND
                       MOVE 0 TO OK
                   END-IF
               END-IF
           END-IF.

       PARSE-REAL.
      *> The C function sscanf reads the number with the exact rounding of the
      *> C library; the COBOL function NUMVAL-F can be one unit in the last place off.
           MOVE 0 TO PARSE-OUT
           CALL "sscanf" USING BY CONTENT
               FUNCTION CONCATENATE(FUNCTION TRIM(PARSE-IN) X"00")
               BY CONTENT Z"%lf" BY REFERENCE PARSE-OUT
           END-CALL.
       END PROGRAM REPLAY.
