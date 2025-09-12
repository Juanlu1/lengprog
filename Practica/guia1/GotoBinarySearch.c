#include <stdio.h>

int main() {
    int size;
    printf("Enter array size: ");
    scanf("%d", &size);

    int arr[size];
    for (int i = 0; i < size; i++) {
        printf("Enter a number: ");
        scanf("%d", &arr[i]);
    }

    int target;
    printf("Enter target: ");
    scanf("%d", &target);

    int left = 0;
    int right = size - 1;
    int found = -1;

search:
    if (left > right) goto end;

    int mid = (left + right) / 2;
    if (arr[mid] == target) {
        found = mid + 1;
        goto end;
    } else if (arr[mid] > target) {
        right = mid - 1;
        goto search;
    } else {
        left = mid + 1;
        goto search;
    }

end:
    if (found != -1) {
        printf("Element found at: %d", found);
    } else {
        printf("Element not found");
    }
}
