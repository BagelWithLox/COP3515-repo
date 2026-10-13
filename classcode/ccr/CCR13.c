/*
 * CCR-013: Statistics Processing
 *
 * Parent process: makes 10 random numbers (1 to 100), prints them on one
 *                 line, and sends them to the child through a pipe.
 * Child process:  gets the numbers and prints count, sum, minimum, maximum,
 *                 average, and percent above average.
 *
 * If anything goes wrong with the pipe, the child, or the data, the program
 * prints an error and stops with exit status 1.
 */

#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

#define COUNT 10
#define LINE "----------------------------------------"

/* Child: read the numbers from the pipe and print the report */
int child(int read_fd) {
  int numbers[COUNT];
  int bytes;
  int i;
  int sum = 0;
  int min;
  int max;
  int above = 0;
  double average;
  double percent;

  printf("Child Process Started (PID: %d)\n", (int)getpid());
  printf("Receiving Numbers...\n");
  fflush(stdout);

  bytes = read(read_fd, numbers, sizeof(numbers));
  close(read_fd);
  if (bytes != (int)sizeof(numbers)) {
    fprintf(stderr, "Error: child did not receive the numbers\n");
    return 1;
  }

  printf("Calculating Statistics...\n");
  fflush(stdout);

  min = numbers[0];
  max = numbers[0];
  for (i = 0; i < COUNT; i++) {
    sum = sum + numbers[i];
    if (numbers[i] < min) {
      min = numbers[i];
    }
    if (numbers[i] > max) {
      max = numbers[i];
    }
  }
  average = (double)sum / COUNT;

  /* number > average is the same as number * COUNT > sum */
  for (i = 0; i < COUNT; i++) {
    if (numbers[i] * COUNT > sum) {
      above++;
    }
  }
  percent = 100.0 * above / COUNT;

  printf("%s\nCount : %d\nSum : %d\nMinimum : %d\nMaximum : %d\n"
         "Average : %.2f\nPercent Above Average : %.2f%%\n%s\n",
         LINE, COUNT, sum, min, max, average, percent, LINE);
  printf("Child Process Finished\n");
  fflush(stdout);
  return 0;
}

int main(void) {
  int numbers[COUNT];
  int fd[2];
  int i;
  int status;
  pid_t pid;

  printf("%s\nData Analytics Solutions\nStatistics Processing\n%s\n", LINE,
         LINE);
  printf("Parent Process Started (PID: %d)\n", (int)getpid());
  fflush(stdout);

  if (pipe(fd) == -1) {
    fprintf(stderr, "Error: could not create the pipe\n");
    return 1;
  }

  pid = fork();
  if (pid < 0) {
    fprintf(stderr, "Error: could not create the child process\n");
    return 1;
  }
  if (pid == 0) {
    close(fd[1]);
    return child(fd[0]);
  }

  /* parent */
  close(fd[0]);

  printf("Generating Numbers...\n");
  srand((unsigned int)getpid());
  printf("Generated Numbers :");
  for (i = 0; i < COUNT; i++) {
    numbers[i] = 1 + rand() % 100;
    printf(" %d", numbers[i]);
  }
  printf("\n");
  fflush(stdout);

  if (write(fd[1], numbers, sizeof(numbers)) != (int)sizeof(numbers)) {
    fprintf(stderr, "Error: could not send the numbers to the child\n");
    close(fd[1]);
    wait(&status);
    return 1;
  }
  close(fd[1]);
  printf("Numbers Sent Successfully\n");
  fflush(stdout);

  wait(&status);
  if (!WIFEXITED(status) || WEXITSTATUS(status) != 0) {
    fprintf(stderr, "Error: the child process failed\n");
    return 1;
  }

  printf("Parent Process Finished\n");
  return 0;
}
