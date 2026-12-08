import { Injectable } from '@nestjs/common';
import { CommonJob } from '../../common/libraries/common.job';
import { QueueService } from '../../common/services/queue.service';

@Injectable()
export class ItemCategoryJob extends CommonJob {
    constructor(protected readonly queueService: QueueService) {
        super('');
    }

    async handle(data: any) {
        return data;
    }
}
