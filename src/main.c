/* Standard includes. */
#include <stdio.h>
#include <stdarg.h>
#include <string.h>
#include <errno.h>
#include <time.h>

#include "pico/stdlib.h"

/* FreeRTOS kernel includes. */
#include "FreeRTOS.h"
#include "task.h"
#include "semphr.h"

#include "rust_lib.h"

void vApplicationIdleHook(void);
void vApplicationTickHook(void);

/* Priorities at which the tasks are created. */
#define mainQUEUE_RECEIVE_TASK_PRIORITY (tskIDLE_PRIORITY + 2)
#define mainQUEUE_SEND_TASK_PRIORITY (tskIDLE_PRIORITY + 1)

/* The values sent to the queue receive task from the queue send task and the
 * queue send software timer respectively. */
#define mainVALUE_SENT_FROM_TASK (100UL)
#define mainVALUE_SENT_FROM_TIMER (200UL)

/* The rate at which data is sent to the queue.  The times are converted from
 * milliseconds to ticks using the pdMS_TO_TICKS() macro. */
#define mainTASK_SEND_FREQUENCY_MS pdMS_TO_TICKS(2000UL)

/* The number of items the queue can hold at once. */
#define mainQUEUE_LENGTH (2)

/*
 * The tasks as described in the comments at the top of this file.
 */
void prvQueueReceiveTask(void *pvParameters);
void prvQueueSendTask(void *pvParameters);

/* The queue used by both tasks. */
QueueHandle_t xQueue;

int main(void)
{

    stdio_init_all();
    /*
    gpio_init(PICO_DEFAULT_LED_PIN);
    gpio_set_dir(PICO_DEFAULT_LED_PIN, GPIO_OUT);
    */

    sleep_ms(2000);

    printf("Starting demo\n");

    /* Create the queue. */
    xQueue = xQueueCreate(mainQUEUE_LENGTH, sizeof(uint32_t));

    /* Start the two tasks as described in the comments at the top of this
     * file. */
    xTaskCreate(prvQueueReceiveTask,             /* The function that implements the task. */
                "Rx",                            /* The text name assigned to the task - for debug only as it is not used by the kernel. */
                configMINIMAL_STACK_SIZE,        /* The size of the stack to allocate to the task. */
                NULL,                            /* The parameter passed to the task - not used in this simple case. */
                mainQUEUE_RECEIVE_TASK_PRIORITY, /* The priority assigned to the task. */
                NULL);                           /* The task handle is not required, so NULL is passed. */

    xTaskCreate(prvQueueSendTask, "Tx", configMINIMAL_STACK_SIZE, NULL, mainQUEUE_SEND_TASK_PRIORITY, NULL);


    printf("Calling rust-main\n");

    rust_main();
    printf("Creating rust task\n");

    xTaskCreate(prvQueueSendTask, "Tx", configMINIMAL_STACK_SIZE, NULL, mainQUEUE_SEND_TASK_PRIORITY, NULL);


    /* Start the tasks and timer running. */
    printf("Starting scheduler\n");
    vTaskStartScheduler();

    /* If all is well, the scheduler will now be running, and the following
     * line will never be reached.  */
    printf("Error: Starting scheduler failed\n");

    return 1;
}

void prvQueueSendTask(void *pvParameters)
{
    TickType_t xNextWakeTime;
    const TickType_t xBlockTime = mainTASK_SEND_FREQUENCY_MS;
    const uint32_t ulValueToSend = mainVALUE_SENT_FROM_TASK;

    /* Prevent the compiler warning about the unused parameter. */
    (void)pvParameters;

    /* Initialise xNextWakeTime - this only needs to be done once. */
    xNextWakeTime = xTaskGetTickCount();

    for (;;)
    {

        BaseType_t success = xQueueSend(xQueue, &ulValueToSend, 0U);
        if (success)
            printf("[Task %s] Sent item to queue\n", pcTaskGetName(NULL));
        else
            printf("[Task %s] Failed to send item to queue\n", pcTaskGetName(NULL));

        printf("Am here, delaying for %d ticks\r\n", xBlockTime);
        vTaskDelay(xBlockTime); // TODO that does not work on RP2350
        //        vTaskDelayUntil( &xNextWakeTime, xBlockTime);
    }
}

void prvQueueReceiveTask(void *pvParameters)
{
    uint32_t ulReceivedValue;

    /* Prevent the compiler warning about the unused parameter. */
    (void)pvParameters;

    for (;;)
    {
        printf("Am rv\r\n");
        /* Wait until something arrives in the queue - this task will block
         * indefinitely provided INCLUDE_vTaskSuspend is set to 1 in
         * FreeRTOSConfig.h.  It will not use any CPU time while it is in the
         * Blocked state. */
        xQueueReceive(xQueue, &ulReceivedValue, portMAX_DELAY);

        if (ulReceivedValue == mainVALUE_SENT_FROM_TASK)
        {
            printf("[Task %s] Received item from queue\n", pcTaskGetName(NULL));
        }
        else
        {
            printf("[Task %s] Received unexpected message\n", pcTaskGetName(NULL));
        }
    }
}

