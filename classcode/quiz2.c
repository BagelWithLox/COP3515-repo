#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_EMPLOYEES 100
#define LINE_SIZE 256

typedef struct {
  int id;
  char *lastName;
  char *firstName;
  double hours;
  double rate;
  double grossPay;
} Employee;

/* Returns a pointer to a newly malloc'd copy of s (caller must free). */
char *copyString(const char *s) {
  char *copy = malloc(strlen(s) + 1); /* +1 for '\0' */
  if (copy != NULL)
    strcpy(copy, s);
  return copy;
}

double calculateGrossPay(double hours, double rate) { return hours * rate; }

/* Parses one line into *emp (pointer parameter). Returns 1 on success, 0 on bad
 * data. */
int parseEmployee(char *line, Employee *emp) {
  char *fields[5];
  char *endp;
  int count = 0;

  line[strcspn(line, "\r\n")] = '\0'; /* strip newline */

  char *token = strtok(line, ",");
  while (token != NULL && count < 5) {
    fields[count++] = token;
    token = strtok(NULL, ",");
  }
  if (count != 5 || token != NULL) /* too few or too many fields */
    return 0;

  emp->id = (int)strtol(fields[0], &endp, 10);
  if (*endp != '\0' || endp == fields[0])
    return 0;

  emp->hours = strtod(fields[3], &endp);
  if (*endp != '\0' || endp == fields[3] || emp->hours < 0)
    return 0;

  emp->rate = strtod(fields[4], &endp);
  if (*endp != '\0' || endp == fields[4] || emp->rate < 0)
    return 0;

  emp->lastName = copyString(fields[1]);
  emp->firstName = copyString(fields[2]);
  if (emp->lastName == NULL || emp->firstName == NULL) {
    free(emp->lastName);
    free(emp->firstName);
    return 0;
  }

  emp->grossPay = calculateGrossPay(emp->hours, emp->rate);
  return 1;
}

/* If the data file does not exist, creates it with sample employees.
   Returns 1 if a new file was created, 0 if it already existed, -1 on failure.
 */
int createFileIfMissing(const char *filename) {
  FILE *fp = fopen(filename, "r");
  if (fp != NULL) {
    fclose(fp);
    return 0;
  }

  fp = fopen(filename, "w");
  if (fp == NULL)
    return -1;

  fputs("1001,Smith,John,40,25.50\n"
        "1002,Doe,Jane,35,30.00\n"
        "1003,Lopez,Maria,45,22.75\n",
        fp);
  fclose(fp);
  return 1;
}

/* Reads the file; returns number of employees loaded, or -1 if file can't be
 * opened. */
int loadEmployees(const char *filename, Employee employees[], int max) {
  FILE *fp = fopen(filename, "r");
  char line[LINE_SIZE];
  int count = 0, lineNo = 0;

  if (fp == NULL)
    return -1;

  while (fgets(line, sizeof(line), fp) != NULL) {
    lineNo++;
    if (line[strspn(line, " \t\r\n")] == '\0') /* skip blank lines */
      continue;
    if (count >= max) {
      printf(
          "Warning: limit of %d employees reached; remaining lines ignored.\n",
          max);
      break;
    }
    if (parseEmployee(line, &employees[count]))
      count++;
    else
      printf("Warning: skipping invalid data on line %d.\n", lineNo);
  }
  fclose(fp);
  return count;
}

void displayEmployees(const Employee employees[], int count) {
  printf("\n%-6s %-15s %-15s %8s %8s %12s\n", "ID", "Last", "First", "Hours",
         "Rate", "Gross Pay");
  for (int i = 0; i < count; i++)
    printf("%-6d %-15s %-15s %8.2f %8.2f %12.2f\n", employees[i].id,
           employees[i].lastName, employees[i].firstName, employees[i].hours,
           employees[i].rate, employees[i].grossPay);
}

/* Returns pointer to matching employee, or NULL if not found. */
Employee *findEmployeeById(Employee employees[], int count, int id) {
  for (int i = 0; i < count; i++)
    if (employees[i].id == id)
      return &employees[i];
  return NULL;
}

/* Returns pointer to employee with highest gross pay, or NULL if count == 0. */
Employee *findHighestPaid(Employee employees[], int count) {
  if (count <= 0)
    return NULL;
  Employee *best = &employees[0];
  for (int i = 1; i < count; i++)
    if (employees[i].grossPay > best->grossPay)
      best = &employees[i];
  return best;
}

void freeEmployees(Employee employees[], int count) {
  for (int i = 0; i < count; i++) {
    free(employees[i].lastName);
    free(employees[i].firstName);
    employees[i].lastName = NULL;
    employees[i].firstName = NULL;
  }
}

/* Prompts with 'prompt', reads a line with fgets into buf (size n), strips
   newline. Returns 1 on success, 0 on end of input. */
int readInput(const char *prompt, char *buf, int n) {
  printf("%s", prompt);
  if (fgets(buf, n, stdin) == NULL)
    return 0;
  buf[strcspn(buf, "\r\n")] = '\0';
  return 1;
}

/* Appends one CSV line to the data file, making sure it starts on a new line.
 */
int appendToFile(const char *filename, const char *csvLine) {
  int needNewline = 0;
  FILE *fp = fopen(filename, "rb");
  if (fp != NULL) {
    if (fseek(fp, -1, SEEK_END) == 0 && fgetc(fp) != '\n')
      needNewline = 1;
    fclose(fp);
  }

  fp = fopen(filename, "a");
  if (fp == NULL)
    return 0;
  if (needNewline)
    fputc('\n', fp);
  fprintf(fp, "%s\n", csvLine);
  fclose(fp);
  return 1;
}

/* Adds an employee typed in by the user to the array (*count is a pointer
   parameter that is updated) and saves it to the file. */
void addEmployee(Employee employees[], int *count, int max,
                 const char *filename) {
  char idText[LINE_SIZE], last[LINE_SIZE], first[LINE_SIZE];
  char hoursText[LINE_SIZE], rateText[LINE_SIZE];
  char csv[5 * LINE_SIZE + 8], copy[5 * LINE_SIZE + 8];
  Employee *e = &employees[*count];

  if (*count >= max) {
    printf("Cannot add: the %d-employee limit has been reached.\n", max);
    return;
  }

  if (!readInput("Employee ID: ", idText, sizeof(idText)) ||
      !readInput("Last name: ", last, sizeof(last)) ||
      !readInput("First name: ", first, sizeof(first)) ||
      !readInput("Hours worked: ", hoursText, sizeof(hoursText)) ||
      !readInput("Hourly rate: ", rateText, sizeof(rateText)))
    return;

  if (strchr(last, ',') || strchr(first, ',')) {
    printf("Names may not contain commas. Employee not added.\n");
    return;
  }

  snprintf(csv, sizeof(csv), "%s,%s,%s,%s,%s", idText, last, first, hoursText,
           rateText);
  strcpy(copy, csv); /* parseEmployee modifies its argument */

  if (!parseEmployee(copy, e)) {
    printf("Invalid input (all fields required; ID, hours and rate must be "
           "valid numbers, "
           "hours and rate not negative). Employee not added.\n");
    return;
  }

  if (findEmployeeById(employees, *count, e->id) != NULL) {
    printf("An employee with ID %d already exists. Employee not added.\n",
           e->id);
    free(e->lastName);
    free(e->firstName);
    return;
  }

  if (!appendToFile(filename, csv))
    printf("Warning: could not save to '%s' (employee kept for this session "
           "only).\n",
           filename);

  (*count)++;
  printf("Added %s, %s (ID %d) - gross pay $%.2f\n", e->lastName, e->firstName,
         e->id, e->grossPay);
}

void searchEmployee(Employee employees[], int count) {
  char input[LINE_SIZE];
  char *endp;

  if (!readInput("Enter employee ID to search: ", input, sizeof(input)))
    return;

  long id = strtol(input, &endp, 10);
  if (endp == input || *endp != '\0') {
    printf("Please enter a numeric ID.\n");
    return;
  }

  Employee *e = findEmployeeById(employees, count, (int)id);
  if (e == NULL)
    printf("Employee %ld not found.\n", id);
  else
    printf("Found: %d %s, %s - %.2f hours @ $%.2f = $%.2f\n", e->id,
           e->lastName, e->firstName, e->hours, e->rate, e->grossPay);
}

void showHighestPaid(Employee employees[], int count) {
  Employee *top = findHighestPaid(employees, count);
  if (top == NULL)
    printf("No employees loaded.\n");
  else
    printf("Highest gross pay: %s, %s (ID %d) - $%.2f\n", top->lastName,
           top->firstName, top->id, top->grossPay);
}

void menuLoop(Employee employees[], int *count, int max, const char *filename) {
  char choice[LINE_SIZE];

  for (;;) {
    printf("\n--- Precision Payroll Services ---\n"
           "1) Display employees\n"
           "2) Search by employee ID\n"
           "3) Add an employee\n"
           "4) Show highest gross pay\n"
           "0) Quit\n");
    if (!readInput("Choice: ", choice, sizeof(choice)))
      break;

    switch (choice[0]) {
    case '1':
      displayEmployees(employees, *count);
      break;
    case '2':
      searchEmployee(employees, *count);
      break;
    case '3':
      addEmployee(employees, count, max, filename);
      break;
    case '4':
      showHighestPaid(employees, *count);
      break;
    case '0':
      return;
    default:
      printf("Invalid choice.\n");
    }
  }
}

int main(int argc, char *argv[]) {
  const char *filename = (argc > 1) ? argv[1] : "employees.txt";
  Employee employees[MAX_EMPLOYEES];

  int created = createFileIfMissing(filename);
  if (created < 0) {
    printf("Error: '%s' does not exist and could not be created.\n", filename);
    return 1;
  }
  if (created == 1)
    printf("File '%s' not found - created it with sample employees.\n",
           filename);

  int count = loadEmployees(filename, employees, MAX_EMPLOYEES);
  if (count < 0) {
    printf("Error: could not open file '%s'.\n", filename);
    return 1;
  }
  if (count == 0)
    printf(
        "No valid employees found in '%s'. You can add some from the menu.\n",
        filename);

  displayEmployees(employees, count);
  showHighestPaid(employees, count);

  menuLoop(employees, &count, MAX_EMPLOYEES, filename);

  freeEmployees(employees, count);
  return 0;
}
