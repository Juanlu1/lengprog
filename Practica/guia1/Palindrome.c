#include <stdio.h>
#include <stdbool.h>
#include <string.h>
#include <ctype.h>

int main() {
    char str1[100];

    printf("Ingrese el string: ");
    scanf("%s", str1);

    int left = 0;
    int right = strlen(str1) - 1;

    bool palindrome = true;
    while (left < right) {
        while (left < right && !isalpha(str1[left])) {
            left++;
        }
        while (right > left && !isalpha(str1[right])) {
            right--;
        }
        if (tolower(str1[left]) != tolower(str1[right])) {
            palindrome = false;
            break;
        }
        left++;
        right--;
    }

    if (palindrome) {
        printf("String is palindrome");
    } else {
        printf("String is not palindrome");
    }

}