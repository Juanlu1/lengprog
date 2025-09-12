#include <stdio.h>
#include <stdlib.h>

struct Node {
    int value;
    struct Node* next;
};

struct Queue {
    struct Node* front;
    struct Node* back;
};

struct Queue* createQueue() {
    struct Queue* q = malloc(sizeof(struct Queue));
    q->front = q->back = NULL;
    return q;
}

void enqueue(struct Queue* q, int value) {
    struct Node* newNode = malloc(sizeof(struct Node));
    newNode->value = value;
    newNode->next = NULL;
    if (!q->back) {
        q->front = q->back = newNode;
        return;
    }
    q->back->next = newNode;
    q->back = newNode;
}

int dequeue(struct Queue* q) {
    if (!q->front) return -1;
    struct Node* temp = q->front;
    int val = temp->value;
    q->front = q->front->next;
    if (!q->front) q->back = NULL;
    free(temp);
    return val;
}

int is_empty(struct Queue* q) {
    return q->front == NULL ? 1 : 0;
}

void freeQueue(struct Queue* q) {
    while (!is_empty(q)) dequeue(q);
    free(q);
}
