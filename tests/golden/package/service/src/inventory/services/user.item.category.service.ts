import { Injectable, NotFoundException } from '@nestjs/common';
import { ItemCategoryEntity } from '../entities/item.category.entity';

@Injectable()
export class UserItemCategoryService {
    async updateActiveStatus(
        id: number,
        ownerId: number,
        is_active: boolean,
    ): Promise<ItemCategoryEntity> {
        const record = await ItemCategoryEntity.first(id);
        if (record?.owner_id !== ownerId) throw new NotFoundException();

        record.is_active = is_active;
        return record.save();
    }
}
