      *> An uncertain call: the Euler load of a column whose Young's modulus is near its limit.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-stability-codes.cpy".
       COPY "ricemath-stability-uncertain.cpy".
       01 RM-DETAIL.
          COPY "ricemath-stability-detail.cpy".
       01 RM-ARGS.
          COPY "ricemath-stability-result.cpy".
       01 RM-CODE USAGE SIGNED-INT.
       01 NAME-ARG PIC X(64) VALUE "RM-EULER-LOAD-U".
       01 NOTE-TEXT PIC X(128).
       PROCEDURE DIVISION.
       MAIN.
      *> e is 1 with std_dev 0.6: e minus 2 std_dev is below zero.
           MOVE 1.0 TO RM-U-VALUE(1)
           MOVE 0.6 TO RM-U-STD-DEV(1)
           MOVE 1.0 TO RM-U-VALUE(2)
           MOVE 10.0 TO RM-U-VALUE(3)
           MOVE 0 TO RM-U-STD-DEV(2) RM-U-STD-DEV(3)
           CALL "RM-EULER-LOAD-U" USING RM-U-VALUE(1) RM-U-STD-DEV(1)
               OMITTED RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1)
               RM-U-GRADIENT(1) RM-DETAIL RM-CODE
           END-CALL
           IF RM-CODE NOT = RM-STABILITY-OK
               DISPLAY "Error: " RM-DETAIL-REASON
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "Euler load: " RM-U-OUT(1) " std_dev " RM-U-OUT-SD(1)
           IF RM-U-NOTE(1) NOT = RM-NOTE-NONE
               CALL "RM-STABILITY-NOTE-TEXT" USING NAME-ARG
                   RM-U-NOTE(1) NOTE-TEXT
               END-CALL
               DISPLAY "Note: " FUNCTION TRIM(NOTE-TEXT)
           END-IF
           STOP RUN.
