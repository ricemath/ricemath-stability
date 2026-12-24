      *> Uncertain calls: the reference table, the near_limit note, an unavailable output and errors.
      *> Usage: uncertain [path of tests/data/uncertain_reference.tsv]
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TABLE-FILE ASSIGN TO WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TABLE-FILE.
       01 TABLE-LINE PIC X(4096).
       WORKING-STORAGE SECTION.
       COPY "ricemath-stability-codes.cpy".
       COPY "ricemath-stability-uncertain.cpy".
       01 WS-PATH PIC X(256) VALUE "tests/data/uncertain_reference.tsv".
       01 WS-FS PIC XX.
       01 WS-ARG PIC X(256).
       01 FAILURES PIC 9(4) VALUE 0.
       01 ROWS PIC 9(4) VALUE 0.
       01 RM-DETAIL.
          COPY "ricemath-stability-detail.cpy".
       01 RM-ARGS.
          COPY "ricemath-stability-result.cpy".
       01 RM-CODE USAGE SIGNED-INT.
       01 PLAIN-CODE USAGE SIGNED-INT.
       01 PLAIN-IN.
          05 PI64 COMP-2 OCCURS 16.
       01 PLAIN-F32.
          05 PF32 COMP-1 OCCURS 16.
       01 PLAIN-OUT.
          05 PO64 COMP-2 OCCURS 2.
       01 PLAIN-OUT32.
          05 PO32 COMP-1 OCCURS 2.
       01 KNOWN PIC 9.
       01 FLD.
          05 F PIC X(2048) OCCURS 6.
       01 ITEM PIC X(128).
       01 ENTRY-NAME PIC X(64).
       01 NAME-ARG PIC X(64).
       01 FN-NAME PIC X(64).
       01 PARSED COMP-2.
       01 EXP-AT PIC 9(4).
       01 EXP-VALUE PIC S9(4).
       01 NIN PIC 9(4).
       01 K PIC 9(4).
       01 PTR PIC 9(5).
       01 LINKED PIC 9.
       01 WANT PIC X(2048).
       01 WANT-G COMP-2 OCCURS 16.
       01 WANT-SD COMP-2.
       01 SCALE-SUM COMP-2.
       01 NA COMP-2.
       01 NB COMP-2.
       01 NS COMP-2.
       01 OK-FLAG PIC 9.
       01 WHAT PIC X(80).
       01 NOTE-TEXT PIC X(128).
       01 BYTES-NAN PIC X(8).
       01 NAN-VALUE REDEFINES BYTES-NAN COMP-2.
       01 BYTES-INF PIC X(8).
       01 INF-VALUE REDEFINES BYTES-INF COMP-2.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-ARG FROM COMMAND-LINE
           IF WS-ARG NOT = SPACES
               MOVE FUNCTION TRIM(WS-ARG) TO WS-PATH
           END-IF
           PERFORM REFERENCE-ROWS
           PERFORM NEAR-LIMIT-NOTE
           PERFORM UNAVAILABLE-NOTE
           PERFORM ERROR-STATUS
           IF ROWS < 18
               MOVE "reference rows were read" TO WHAT
               PERFORM FAIL
           END-IF
           IF FAILURES > 0
               DISPLAY "UNCERTAIN FAILED " FAILURES
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "UNCERTAIN OK"
           END-IF
           STOP RUN.

       FAIL.
           ADD 1 TO FAILURES
           DISPLAY "uncertain: failed: " FUNCTION TRIM(WHAT).

      *> Compare NA with NB; the allowed difference is 1e-9 of the larger of NB and NS.
       CLOSE-TO.
           MOVE 0 TO OK-FLAG
           COMPUTE NA = FUNCTION ABS(NA - NB)
           MOVE FUNCTION ABS(NB) TO NB
           IF NS > NB
               MOVE NS TO NB
           END-IF
           IF NA <= 0.000000001 * NB
               MOVE 1 TO OK-FLAG
           END-IF.

      *> Split a line at its tabs into F(1) to F(6).
       SPLIT-LINE.
           MOVE SPACES TO FLD
           MOVE 1 TO PTR
           UNSTRING TABLE-LINE DELIMITED BY X"09"
               INTO F(1) F(2) F(3) F(4) F(5) F(6) WITH POINTER PTR
           END-UNSTRING.

      *> Read the comma list in WANT into PI64 (inputs), by count in NIN.
      *> Read the number in ITEM into PARSED. NUMVAL-F cannot take a very small exponent
      *> with a long mantissa, so the exponent is split off.
       PARSE-NUMBER.
           MOVE 0 TO EXP-AT
           INSPECT ITEM TALLYING EXP-AT FOR CHARACTERS BEFORE INITIAL "e"
           IF EXP-AT < 128 AND ITEM(EXP-AT + 1:1) = "e"
               COMPUTE EXP-VALUE = FUNCTION NUMVAL(ITEM(EXP-AT + 2:))
               COMPUTE PARSED = FUNCTION NUMVAL-F(ITEM(1:EXP-AT))
                   * 10 ** EXP-VALUE
           ELSE
               COMPUTE PARSED = FUNCTION NUMVAL-F(ITEM)
           END-IF.

       COUNT-ITEMS.
           MOVE 1 TO NIN
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 2048
               IF F(2)(K:1) = ","
                   ADD 1 TO NIN
               END-IF
           END-PERFORM.

       REFERENCE-ROWS.
           OPEN INPUT TABLE-FILE
           IF WS-FS NOT = "00"
               MOVE "open the reference table" TO WHAT
               PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           PERFORM UNTIL 1 = 0
               READ TABLE-FILE
                   AT END EXIT PERFORM
               END-READ
               IF TABLE-LINE(1:1) NOT = "#" AND TABLE-LINE(1:8) NOT = "function"
                   PERFORM ONE-ROW
               END-IF
           END-PERFORM
           CLOSE TABLE-FILE.

       ONE-ROW.
           PERFORM SPLIT-LINE
           MOVE FUNCTION TRIM(F(1)) TO FN-NAME
           PERFORM COUNT-ITEMS
           MOVE 1 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > NIN
               MOVE SPACES TO ITEM
               UNSTRING F(2) DELIMITED BY "," OR SPACE INTO ITEM WITH POINTER PTR
               END-UNSTRING
               PERFORM PARSE-NUMBER
               MOVE PARSED TO RM-U-VALUE(K) PI64(K)
           END-PERFORM
           MOVE 1 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > NIN
               MOVE SPACES TO ITEM
               UNSTRING F(3) DELIMITED BY "," OR SPACE INTO ITEM WITH POINTER PTR
               END-UNSTRING
               PERFORM PARSE-NUMBER
               MOVE PARSED TO RM-U-STD-DEV(K)
           END-PERFORM
           MOVE 1 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > NIN
               MOVE SPACES TO ITEM
               UNSTRING F(5) DELIMITED BY "," OR SPACE INTO ITEM WITH POINTER PTR
               END-UNSTRING
               PERFORM PARSE-NUMBER
               MOVE PARSED TO WANT-G(K)
           END-PERFORM
           MOVE F(6) TO ITEM
           PERFORM PARSE-NUMBER
           MOVE PARSED TO WANT-SD
           MOVE 0 TO LINKED
           IF FUNCTION TRIM(F(4)) = "linked"
               MOVE 1 TO LINKED
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > NIN * NIN
                   MOVE 1 TO RM-U-CORR(K)
               END-PERFORM
           END-IF
           CALL "RMDISPATCH" USING FN-NAME PLAIN-IN PLAIN-F32 PLAIN-OUT
               PLAIN-OUT32 PLAIN-CODE RM-DETAIL KNOWN
           END-CALL
           MOVE SPACES TO ENTRY-NAME
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > RM-U-COUNT
               IF RM-U-PLAIN(K) = FN-NAME
                   MOVE RM-U-NAME(K) TO ENTRY-NAME
               END-IF
           END-PERFORM
           IF ENTRY-NAME = SPACES
               MOVE "name of the uncertain call" TO WHAT
               PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           IF LINKED = 1
               CALL ENTRY-NAME USING RM-U-VALUE(1) RM-U-STD-DEV(1) RM-U-CORR(1)
                   RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1) RM-U-GRADIENT(1) RM-DETAIL
                   RM-CODE
               END-CALL
           ELSE
               CALL ENTRY-NAME USING RM-U-VALUE(1) RM-U-STD-DEV(1) OMITTED
                   RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1) RM-U-GRADIENT(1) RM-DETAIL
                   RM-CODE
               END-CALL
           END-IF
           ADD 1 TO ROWS
           MOVE FUNCTION CONCATENATE(FUNCTION TRIM(FN-NAME) ": status") TO WHAT
           IF RM-CODE NOT = 0 OR PLAIN-CODE NOT = 0 OR KNOWN NOT = 1
               PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE FUNCTION CONCATENATE(FUNCTION TRIM(FN-NAME) ": value bits") TO WHAT
           IF RM-U-OUT(1) NOT = PO64(1)
               PERFORM FAIL
           END-IF
           MOVE 0 TO SCALE-SUM
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > NIN
               MOVE RM-U-GRADIENT(K) TO NA
               MOVE WANT-G(K) TO NB
               MOVE 0 TO NS
               PERFORM CLOSE-TO
               IF OK-FLAG = 0
                   MOVE FUNCTION CONCATENATE(FUNCTION TRIM(FN-NAME)
                       ": gradient") TO WHAT
                   PERFORM FAIL
               END-IF
               COMPUTE SCALE-SUM = SCALE-SUM
                   + FUNCTION ABS(WANT-G(K) * RM-U-STD-DEV(K))
           END-PERFORM
           MOVE RM-U-OUT-SD(1) TO NA
           MOVE WANT-SD TO NB
           MOVE SCALE-SUM TO NS
           PERFORM CLOSE-TO
           IF OK-FLAG = 0
               MOVE FUNCTION CONCATENATE(FUNCTION TRIM(FN-NAME) ": std_dev")
                   TO WHAT
               PERFORM FAIL
           END-IF.

       NEAR-LIMIT-NOTE.
           MOVE 1.0 TO RM-U-VALUE(1)
           MOVE 0.6 TO RM-U-STD-DEV(1)
           MOVE 1.0 TO RM-U-VALUE(2)
           MOVE 0 TO RM-U-STD-DEV(2) RM-U-STD-DEV(3)
           MOVE 10.0 TO RM-U-VALUE(3)
           CALL "RM-EULER-LOAD-U" USING RM-U-VALUE(1) RM-U-STD-DEV(1)
               OMITTED RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1) RM-U-GRADIENT(1)
               RM-DETAIL RM-CODE
           END-CALL
           MOVE "near_limit gives the success status" TO WHAT
           IF RM-CODE NOT = RM-STABILITY-OK
               PERFORM FAIL
           END-IF
           MOVE "near_limit gives the full result" TO WHAT
           IF RM-U-OUT-SD(1) NOT > 0
               PERFORM FAIL
           END-IF
           MOVE "RM-EULER-LOAD-U" TO NAME-ARG
           CALL "RM-STABILITY-NOTE-TEXT" USING NAME-ARG RM-U-NOTE(1) NOTE-TEXT
           END-CALL
           MOVE "near_limit note text" TO WHAT
           IF FUNCTION TRIM(NOTE-TEXT) NOT = "near_limit: e"
               DISPLAY "note text: " FUNCTION TRIM(NOTE-TEXT)
               PERFORM FAIL
           END-IF
           MOVE 0 TO RM-U-STD-DEV(1)
           CALL "RM-EULER-LOAD-U" USING RM-U-VALUE(1) RM-U-STD-DEV(1)
               OMITTED RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1) RM-U-GRADIENT(1)
               RM-DETAIL RM-CODE
           END-CALL
           MOVE "exact inputs have no std_dev and no note" TO WHAT
           IF RM-CODE NOT = 0 OR RM-U-OUT-SD(1) NOT = 0
               OR RM-U-NOTE(1) NOT = RM-NOTE-NONE
               PERFORM FAIL
           END-IF.

       UNAVAILABLE-NOTE.
      *> The two plate modes cross at alpha = sqrt(2): k is a corner, m is a jump.
           MOVE 1.4242135623730951 TO RM-U-VALUE(1)
           MOVE 0.02 TO RM-U-STD-DEV(1)
           CALL "RM-PLATE-K-COMPR-U" USING RM-U-VALUE(1)
               RM-U-STD-DEV(1) OMITTED RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1)
               RM-U-GRADIENT(1) RM-DETAIL RM-CODE
           END-CALL
           MOVE "unavailable: status" TO WHAT
           IF RM-CODE NOT = 0
               PERFORM FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE "RM-PLATE-K-COMPR-U" TO NAME-ARG
           CALL "RM-STABILITY-NOTE-TEXT" USING NAME-ARG RM-U-NOTE(1) NOTE-TEXT
           END-CALL
           MOVE "k has the near_limit note with the input name" TO WHAT
           IF FUNCTION TRIM(NOTE-TEXT) NOT = "near_limit: alpha"
               DISPLAY "note text: " FUNCTION TRIM(NOTE-TEXT)
               PERFORM FAIL
           END-IF
           MOVE "RM-PLATE-K-COMPR-U" TO NAME-ARG
           CALL "RM-STABILITY-NOTE-TEXT" USING NAME-ARG RM-U-NOTE(2) NOTE-TEXT
           END-CALL
           MOVE "m has the unavailable note with a reason" TO WHAT
           IF NOTE-TEXT(1:13) NOT = "unavailable: " OR NOTE-TEXT(14:1) = SPACE
               DISPLAY "note text: " FUNCTION TRIM(NOTE-TEXT)
               PERFORM FAIL
           END-IF.

       ERROR-STATUS.
      *> A nominal value outside its range: the status names the input.
           MOVE -1.0 TO RM-U-VALUE(1)
           MOVE 1.0 TO RM-U-VALUE(2) RM-U-VALUE(3)
           MOVE 0 TO RM-U-STD-DEV(1) RM-U-STD-DEV(2) RM-U-STD-DEV(3)
           PERFORM CALL-EULER-LOAD
           INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
           MOVE "nominal outside the range" TO WHAT
           IF RM-CODE = 0 OR FUNCTION TRIM(RM-DETAIL-FIELD) NOT = "e"
               PERFORM FAIL
           END-IF
      *> A std_dev that is negative, infinite or NaN: the detail names std_dev.
           MOVE 1.0 TO RM-U-VALUE(1)
           MOVE -0.5 TO RM-U-STD-DEV(2)
           PERFORM CALL-EULER-LOAD
           MOVE "negative std_dev" TO WHAT
           IF RM-CODE = 0 OR RM-DETAIL-FIELD(1:7) NOT = "std_dev"
               PERFORM FAIL
           END-IF
           MOVE X"000000000000F07F" TO BYTES-INF
           MOVE INF-VALUE TO RM-U-STD-DEV(2)
           PERFORM CALL-EULER-LOAD
           MOVE "infinite std_dev" TO WHAT
           IF RM-CODE = 0 OR RM-DETAIL-FIELD(1:7) NOT = "std_dev"
               PERFORM FAIL
           END-IF
           MOVE X"000000000000F87F" TO BYTES-NAN
           MOVE NAN-VALUE TO RM-U-STD-DEV(2)
           PERFORM CALL-EULER-LOAD
           MOVE "NaN std_dev" TO WHAT
           IF RM-CODE = 0 OR RM-DETAIL-FIELD(1:7) NOT = "std_dev"
               PERFORM FAIL
           END-IF.

       CALL-EULER-LOAD.
           MOVE SPACES TO RM-DETAIL-FIELD
           CALL "RM-EULER-LOAD-U" USING RM-U-VALUE(1) RM-U-STD-DEV(1)
               OMITTED RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1) RM-U-GRADIENT(1)
               RM-DETAIL RM-CODE
           END-CALL.
