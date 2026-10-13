/*
 * survey_summary.c
 * CCR-012 - Insight Market Research Group
 *
 * Asks how many survey scores will be entered, reserves exactly that much
 * memory, reads the scores (decimals allowed), prints the highest / lowest /
 * average, and then frees the memory.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_SCORES 10 /* most scores allowed in one survey */
#define MIN_SCORE 0
#define MAX_SCORE 100

/*
 * Shows the prompt and reads one number between min and max.
 * If allowDecimal is 0, only whole numbers are accepted.
 * If the input is not valid, it shows an error and asks again.
 * Returns -1 if the input ends (no more data to read).
 */
double readNumber(const char *prompt, double min, double max,
                  int allowDecimal) {
  char line[100];
  char *end;
  double value;
  int foundDigits;
  int valid;
  int i;
  int ch;

  while (1) {
    printf("%s", prompt);

    if (fgets(line, sizeof(line), stdin) == NULL) {
      return -1;
    }

    valid = 1;

    /* Line was too long for the buffer: throw away the rest of it */
    if (strchr(line, '\n') == NULL && !feof(stdin)) {
      while ((ch = getchar()) != '\n' && ch != EOF) {
      }
      valid = 0;
    }

    /* Only digits, + and -, spaces, and a decimal point (if allowed) */
    for (i = 0; valid && line[i] != '\0'; i++) {
      ch = line[i];
      if (!((ch >= '0' && ch <= '9') || ch == '+' || ch == '-' || ch == ' ' ||
            ch == '\t' || ch == '\r' || ch == '\n' ||
            (ch == '.' && allowDecimal))) {
        valid = 0;
      }
    }

    if (valid) {
      value = strtod(line, &end);
      foundDigits = (end != line);

      /* Skip spaces after the number */
      while (*end == ' ' || *end == '\t' || *end == '\r' || *end == '\n') {
        end++;
      }

      /* Must have found digits, nothing left over, and be in range */
      if (!foundDigits || *end != '\0' || !(value >= min && value <= max)) {
        valid = 0;
      }
    }

    if (!valid) {
      printf("Error: please enter %s from %g to %g.\n",
             allowDecimal ? "a number" : "a whole number", min, max);
      continue;
    }

    if (value == 0) {
      value = 0; /* turns "-0" into a plain 0 */
    }
    return value;
  }
}

/* Prints the summary report */
void printReport(int count, double highest, double lowest, double average) {
  /* %.10g shows 96 as 96 and 87.5 as 87.5 */
  printf("\n");
  printf("----------------------------------------\n");
  printf("Insight Market Research Group\n");
  printf("Survey Summary Report\n");
  printf("----------------------------------------\n");
  printf("Survey Responses : %d\n", count);
  printf("Highest Score    : %.10g\n", highest);
  printf("Lowest Score     : %.10g\n", lowest);
  printf("Average Score    : %.2f\n", average);
}

int main(void) {
  int count;
  double *scores;
  int i;
  double highest;
  double lowest;
  double sum = 0;
  double average;
  char prompt[20];

  /* Ask how many scores there will be */
  count = (int)readNumber("Number of Survey Scores: ", 1, MAX_SCORES, 0);
  if (count == -1) {
    printf("Error: no input was received.\n");
    return 1;
  }

  /* Reserve memory for exactly that many scores */
  scores = (double *)malloc(count * sizeof(double));
  if (scores == NULL) {
    printf("Error: not enough memory to store the scores.\n");
    return 1;
  }

  /* Read each score */
  for (i = 0; i < count; i++) {
    sprintf(prompt, "Score %d: ", i + 1);
    scores[i] = readNumber(prompt, MIN_SCORE, MAX_SCORE, 1);
    if (scores[i] < 0) {
      printf("Error: input ended before all scores were entered.\n");
      free(scores);
      return 1;
    }
  }

  /* Find highest, lowest, and the total */
  highest = scores[0];
  lowest = scores[0];
  for (i = 0; i < count; i++) {
    if (scores[i] > highest) {
      highest = scores[i];
    }
    if (scores[i] < lowest) {
      lowest = scores[i];
    }
    sum += scores[i];
  }

  /* The tiny extra amount makes exact ties (like 0.125) round up to 0.13 */
  average = sum / count + 0.000000001;
  printReport(count, highest, lowest, average);

  /* Give the memory back */
  free(scores);
  scores = NULL;

  printf("\nMemory released successfully.\n");
  printf("Program completed.\n");

  return 0;
}
